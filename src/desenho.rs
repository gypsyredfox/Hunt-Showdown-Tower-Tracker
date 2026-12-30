//! Desenha o mapa por cima do jogo sem navegador e sem a placa de vídeo: vetores e letras viram uma imagem na memória
//! (Direct2D no modo de software) e a imagem vai para uma janela transparente do Windows. Só desenha quando algo muda.

use std::ffi::c_void;

use windows::core::{w, Interface, Result, PCWSTR};
use windows::Win32::Foundation::{COLORREF, HWND, POINT, RECT, SIZE};
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::WindowsAndMessaging::{UpdateLayeredWindow, ULW_ALPHA};
use windows_numerics::{Matrix3x2, Vector2};

pub type Arquivos = Box<dyn Fn(&str) -> Option<Vec<u8>> + Send>;

pub const fn cor(rgb: u32, a: f32) -> D2D1_COLOR_F {
    D2D1_COLOR_F { r: (rgb >> 16 & 255) as f32 / 255.0, g: (rgb >> 8 & 255) as f32 / 255.0, b: (rgb & 255) as f32 / 255.0, a }
}
pub const CLARA: D2D1_COLOR_F = cor(0xdae2e4, 1.0);
pub const APAGADA: D2D1_COLOR_F = cor(0x889ba2, 1.0);

#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub struct Caixa {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}
impl Caixa {
    pub fn nova(x: f32, y: f32, w: f32, h: f32) -> Self {
        Caixa { x, y, w, h }
    }
    pub fn tem(&self, x: f32, y: f32) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h
    }
    pub fn cresce(&self, n: f32) -> Self {
        Caixa { x: self.x - n, y: self.y - n, w: self.w + 2.0 * n, h: self.h + 2.0 * n }
    }
    fn r(&self) -> D2D_RECT_F {
        D2D_RECT_F { left: self.x, top: self.y, right: self.x + self.w, bottom: self.y + self.h }
    }
}

/// Imagem do tamanho de uma janela, na memória comum.
pub struct Folha {
    dc: HDC,
    bmp: HBITMAP,
    antes: HGDIOBJ,
    bits: *mut u8,
    pub w: i32,
    pub h: i32,
}
impl Folha {
    pub fn nova(w: i32, h: i32) -> Option<Folha> {
        unsafe {
            let dc = CreateCompatibleDC(None);
            let info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER { biSize: 40, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..Default::default() },
                ..Default::default()
            };
            let mut bits: *mut c_void = std::ptr::null_mut();
            let Ok(bmp) = CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0) else {
                let _ = DeleteDC(dc);
                return None;
            };
            let antes = SelectObject(dc, bmp.into());
            Some(Folha { dc, bmp, antes, bits: bits as *mut u8, w, h })
        }
    }
    #[cfg(test)]
    pub fn pontos(&self) -> &[u8] {
        unsafe {
            let _ = GdiFlush();
            std::slice::from_raw_parts(self.bits, (self.w * self.h * 4) as usize)
        }
    }
    fn limpar(&self) {
        unsafe {
            let _ = GdiFlush();
            std::ptr::write_bytes(self.bits, 0, (self.w * self.h * 4) as usize);
        }
    }
    /// Põe a imagem na janela transparente, no lugar (x, y) da tela.
    pub fn mostrar(&self, janela: HWND, x: i32, y: i32) {
        let mistura = BLENDFUNCTION { BlendOp: 0, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: 1 };
        unsafe {
            let _ = UpdateLayeredWindow(janela, None, Some(&POINT { x, y }), Some(&SIZE { cx: self.w, cy: self.h }), Some(self.dc), Some(&POINT::default()), COLORREF(0), Some(&mistura), ULW_ALPHA);
        }
    }
}
impl Drop for Folha {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.antes);
            let _ = DeleteObject(self.bmp.into());
            let _ = DeleteDC(self.dc);
        }
    }
}

/// Lê os vetores do painel: só têm retas (M, L e Z). Devolve cada forma com a sua opacidade.
fn formas(f: &ID2D1Factory, svg: &str) -> Result<Vec<(ID2D1PathGeometry, f32)>> {
    let mut v = Vec::new();
    for p in svg.split("<path").skip(1) {
        let campo = |n: &str| p.split_once(&format!(" {n}=\"")).and_then(|r| r.1.split_once('"')).map(|r| r.0);
        let g = unsafe { f.CreatePathGeometry()? };
        unsafe {
            let s = g.Open()?;
            s.SetFillMode(if campo("fill-rule") == Some("evenodd") { D2D1_FILL_MODE_ALTERNATE } else { D2D1_FILL_MODE_WINDING });
            for parte in campo("d").unwrap_or("").split('M').skip(1) {
                let n: Vec<f32> = parte.split(|c: char| "LZ, ".contains(c)).filter(|x| !x.is_empty()).filter_map(|x| x.parse().ok()).collect();
                let pts: Vec<Vector2> = n.chunks_exact(2).map(|p| Vector2 { X: p[0], Y: p[1] }).collect();
                if let Some((a, resto)) = pts.split_first() {
                    s.BeginFigure(*a, D2D1_FIGURE_BEGIN_FILLED);
                    s.AddLines(resto);
                    s.EndFigure(D2D1_FIGURE_END_CLOSED);
                }
            }
            s.Close()?;
        }
        v.push((g, campo("opacity").and_then(|o| o.parse().ok()).unwrap_or(1.0)));
    }
    Ok(v)
}

/// Imagem lida de um arquivo do programa, pronta para desenhar (BGRA com a transparência já multiplicada).
pub struct Imagem {
    w: u32,
    h: u32,
    d: Vec<u8>,
}
/// Decodifica um WebP: (largura, altura, bytes por ponto, pontos).
pub fn webp(b: &[u8]) -> Option<(u32, u32, usize, Vec<u8>)> {
    let mut l = image_webp::WebPDecoder::new(std::io::Cursor::new(b)).ok()?;
    let (w, h) = l.dimensions();
    let mut d = vec![0; l.output_buffer_size()?];
    l.read_image(&mut d).ok()?;
    Some((w, h, if l.has_alpha() { 4 } else { 3 }, d))
}
fn imagem(b: &[u8]) -> Option<Imagem> {
    let (w, h, n, d) = webp(b)?;
    let d = d.chunks_exact(n).flat_map(|p| {
        let a = if n == 4 { p[3] as u32 } else { 255 };
        let m = |c: u8| ((c as u32 * a + 127) / 255) as u8;
        [m(p[2]), m(p[1]), m(p[0]), a as u8]
    });
    Some(Imagem { w, h, d: d.collect() })
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ponto {
    Torre,
    Presente,
}

pub struct Pintor {
    f: ID2D1Factory,
    dw: IDWriteFactory5,
    carga: IDWriteInMemoryFontFileLoader,
    letras: IDWriteFontCollection1,
    redonda: ID2D1StrokeStyle,
    certo: ID2D1PathGeometry,
    lacos: ID2D1PathGeometry,
    topo: Vec<(ID2D1PathGeometry, f32)>,
    moldura: Vec<(ID2D1PathGeometry, f32)>,
    icones: Vec<Option<Imagem>>,
    foto: Option<(String, Option<Imagem>)>,
    arquivos: Arquivos,
}
impl Drop for Pintor {
    fn drop(&mut self) {
        let _ = unsafe { self.dw.UnregisterFontFileLoader(&self.carga) };
    }
}

fn v2(x: f32, y: f32) -> Vector2 {
    Vector2 { X: x, Y: y }
}
fn linha(f: &ID2D1Factory, monta: impl Fn(&ID2D1GeometrySink)) -> Result<ID2D1PathGeometry> {
    unsafe {
        let g = f.CreatePathGeometry()?;
        let s = g.Open()?;
        monta(&s);
        s.Close()?;
        Ok(g)
    }
}

impl Pintor {
    pub fn novo(arquivos: Arquivos, marcas: &[&str]) -> Result<Pintor> {
        static CRIMSON: &[u8] = include_bytes!("../fontes/crimson.ttf");
        unsafe {
            let f: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let dw: IDWriteFactory5 = DWriteCreateFactory(DWRITE_FACTORY_TYPE_ISOLATED)?;
            let carga = dw.CreateInMemoryFontFileLoader()?;
            dw.RegisterFontFileLoader(&carga)?;
            let arq = carga.CreateInMemoryFontFileReference(&dw, CRIMSON.as_ptr() as *const c_void, CRIMSON.len() as u32, None)?;
            let conj = dw.CreateFontSetBuilder()?;
            conj.AddFontFile(&arq)?;
            let letras = dw.CreateFontCollectionFromFontSet(&conj.CreateFontSet()?)?;
            let redonda = f.CreateStrokeStyle(
                &D2D1_STROKE_STYLE_PROPERTIES { startCap: D2D1_CAP_STYLE_ROUND, endCap: D2D1_CAP_STYLE_ROUND, dashCap: D2D1_CAP_STYLE_ROUND, lineJoin: D2D1_LINE_JOIN_ROUND, miterLimit: 10.0, ..Default::default() },
                None,
            )?;
            let certo = linha(&f, |s| {
                s.BeginFigure(v2(12.5, 20.5), D2D1_FIGURE_BEGIN_HOLLOW);
                s.AddLines(&[v2(18.0, 26.0), v2(28.0, 14.5)]);
                s.EndFigure(D2D1_FIGURE_END_OPEN);
            })?;
            let lacos = linha(&f, |s| {
                for m in [-1.0, 1.0] {
                    let c = |x: f32, y: f32| v2(20.0 + m * x, 14.0 + y);
                    s.BeginFigure(c(0.0, 0.0), D2D1_FIGURE_BEGIN_HOLLOW);
                    s.AddBezier(&D2D1_BEZIER_SEGMENT { point1: c(2.4, -4.6), point2: c(7.4, -4.4), point3: c(6.6, -0.8) });
                    s.AddBezier(&D2D1_BEZIER_SEGMENT { point1: c(6.0, 1.2), point2: c(2.2, 0.8), point3: c(0.0, 0.0) });
                    s.EndFigure(D2D1_FIGURE_END_CLOSED);
                }
            })?;
            let svg = |n: &str| arquivos(n).and_then(|b| String::from_utf8(b).ok()).unwrap_or_default();
            let (topo, moldura) = (formas(&f, &svg("img/painel/topo.svg"))?, formas(&f, &svg("img/painel/moldura.svg"))?);
            let icones = marcas.iter().map(|m| arquivos(&format!("img/marcas/{m}.webp")).and_then(|b| imagem(&b))).collect();
            Ok(Pintor { f, dw, carga, letras, redonda, certo, lacos, topo, moldura, icones, foto: None, arquivos })
        }
    }
    /// Texto medido, para saber o tamanho antes de desenhar. partes: (texto, cor, tamanho, espaço entre letras em em).
    pub fn texto(&self, lingua: &str, s: &str, tam: f32, espaco: f32, altura: f32, largura: Option<f32>) -> Result<IDWriteTextLayout> {
        let w16 = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
        let (l, t) = (w16(lingua), s.encode_utf16().collect::<Vec<u16>>());
        unsafe {
            // a Crimson não tem cirílico: a mesma letra da janela principal
            let f = if matches!(lingua, "ru" | "uk") {
                self.dw.CreateTextFormat(w!("Palatino Linotype"), None, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, tam, PCWSTR(l.as_ptr()))?
            } else {
                self.dw.CreateTextFormat(w!("Crimson Text"), &self.letras.cast::<IDWriteFontCollection>()?, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, tam, PCWSTR(l.as_ptr()))?
            };
            f.SetWordWrapping(if largura.is_some() { DWRITE_WORD_WRAPPING_WRAP } else { DWRITE_WORD_WRAPPING_NO_WRAP })?;
            let c = self.dw.CreateTextLayout(&t, &f, largura.unwrap_or(1e5), 1e5)?;
            c.SetLineSpacing(DWRITE_LINE_SPACING_METHOD_UNIFORM, altura, altura * 0.5 + tam * 0.299)?;
            if espaco != 0.0 {
                c.cast::<IDWriteTextLayout1>()?.SetCharacterSpacing(0.0, espaco * tam, 0.0, DWRITE_TEXT_RANGE { startPosition: 0, length: t.len() as u32 })?;
            }
            Ok(c)
        }
    }
    pub fn largura(t: &IDWriteTextLayout) -> f32 {
        let mut m = DWRITE_TEXT_METRICS::default();
        let _ = unsafe { t.GetMetrics(&mut m) };
        m.widthIncludingTrailingWhitespace
    }
    pub fn linhas(t: &IDWriteTextLayout) -> f32 {
        let mut m = DWRITE_TEXT_METRICS::default();
        let _ = unsafe { t.GetMetrics(&mut m) };
        m.lineCount.max(1) as f32
    }
    /// Lê a foto do lugar; fica só a última.
    pub fn abrir_foto(&mut self, nome: &str) -> bool {
        if self.foto.as_ref().is_none_or(|f| f.0 != nome) {
            let i = (self.arquivos)(nome).and_then(|b| imagem(&b));
            self.foto = Some((nome.into(), i));
        }
        self.foto.as_ref().is_some_and(|f| f.1.is_some())
    }
    pub fn desenhar(&self, folha: &Folha, faz: impl FnOnce(&Tela) -> Result<()>) -> Result<()> {
        folha.limpar();
        unsafe {
            let alvo = self.f.CreateDCRenderTarget(&D2D1_RENDER_TARGET_PROPERTIES {
                r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE,
                pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
                dpiX: 96.0,
                dpiY: 96.0,
                usage: D2D1_RENDER_TARGET_USAGE_NONE,
                minLevel: D2D1_FEATURE_LEVEL_DEFAULT,
            })?;
            alvo.BindDC(folha.dc, &RECT { left: 0, top: 0, right: folha.w, bottom: folha.h })?;
            alvo.BeginDraw();
            alvo.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            let pincel = alvo.CreateSolidColorBrush(&CLARA, None)?;
            let t = Tela { p: self, a: alvo.cast()?, pincel };
            let r = faz(&t);
            alvo.EndDraw(None, None)?;
            r
        }
    }
}

pub struct Tela<'a> {
    p: &'a Pintor,
    a: ID2D1RenderTarget,
    pincel: ID2D1SolidColorBrush,
}
impl Tela<'_> {
    fn tinta(&self, c: D2D1_COLOR_F) -> &ID2D1SolidColorBrush {
        unsafe { self.pincel.SetColor(&c) };
        &self.pincel
    }
    fn lugar(&self, x: f32, y: f32, ex: f32, ey: f32) {
        unsafe { self.a.SetTransform(&Matrix3x2 { M11: ex, M12: 0.0, M21: 0.0, M22: ey, M31: x, M32: y }) };
    }
    fn normal(&self) {
        self.lugar(0.0, 0.0, 1.0, 1.0);
    }
    pub fn encher(&self, c: Caixa, k: D2D1_COLOR_F) {
        unsafe { self.a.FillRectangle(&c.r(), self.tinta(k)) };
    }
    /// Borda por dentro da caixa, como no CSS.
    pub fn borda(&self, c: Caixa, g: f32, k: D2D1_COLOR_F) {
        unsafe { self.a.DrawRectangle(&c.cresce(-g / 2.0).r(), self.tinta(k), g, None) };
    }
    pub fn degrade(&self, c: Caixa, de: D2D1_COLOR_F, ate: D2D1_COLOR_F) -> Result<()> {
        unsafe {
            let p = [D2D1_GRADIENT_STOP { position: 0.0, color: de }, D2D1_GRADIENT_STOP { position: 1.0, color: ate }];
            let g = self.a.CreateGradientStopCollection(&p, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP)?;
            let b = self.a.CreateLinearGradientBrush(&D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: v2(0.0, c.y), endPoint: v2(0.0, c.y + c.h) }, None, &g)?;
            self.a.FillRectangle(&c.r(), &b);
        }
        Ok(())
    }
    pub fn escrever(&self, t: &IDWriteTextLayout, x: f32, y: f32, k: D2D1_COLOR_F) {
        unsafe { self.a.DrawTextLayout(v2(x, y), t, self.tinta(k), D2D1_DRAW_TEXT_OPTIONS_NONE) };
    }
    /// Pinta um trecho do texto (em unidades UTF-16) com outra cor.
    pub fn colorir(&self, t: &IDWriteTextLayout, de: u32, quantas: u32, k: D2D1_COLOR_F) -> Result<()> {
        unsafe {
            let b = self.a.CreateSolidColorBrush(&k, None)?;
            t.SetDrawingEffect(&b, DWRITE_TEXT_RANGE { startPosition: de, length: quantas })
        }
    }
    fn figura(&self, i: &Imagem, c: Caixa, opacidade: f32) -> Result<()> {
        unsafe {
            let p = D2D1_BITMAP_PROPERTIES { pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED }, dpiX: 96.0, dpiY: 96.0 };
            // reduzir muito de uma vez deixa a imagem serrilhada: antes, metades exatas
            let (mut w, mut h, mut d) = (i.w, i.h, std::borrow::Cow::Borrowed(&i.d));
            while w as f32 >= c.w * 2.0 && w > 8 && h > 8 {
                let (nw, nh, mut n) = (w / 2, h / 2, Vec::with_capacity((w / 2 * (h / 2) * 4) as usize));
                for y in 0..nh as usize {
                    for x in 0..nw as usize {
                        let k = (y * 2 * w as usize + x * 2) * 4;
                        let b = k + w as usize * 4;
                        n.extend((0..4).map(|j| ((d[k + j] as u32 + d[k + 4 + j] as u32 + d[b + j] as u32 + d[b + 4 + j] as u32 + 2) / 4) as u8));
                    }
                }
                (w, h, d) = (nw, nh, std::borrow::Cow::Owned(n));
            }
            let b = self.a.CreateBitmap(D2D_SIZE_U { width: w, height: h }, Some(d.as_ptr() as *const c_void), w * 4, &p)?;
            self.a.DrawBitmap(&b, Some(&c.r()), opacidade, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, None);
        }
        Ok(())
    }
    pub fn foto(&self, c: Caixa) -> Result<()> {
        self.encher(c, cor(0x14181c, 1.0));
        match self.p.foto.as_ref().and_then(|f| f.1.as_ref()) {
            Some(i) => self.figura(i, c, 1.0),
            None => Ok(()),
        }
    }
    pub fn icone(&self, n: usize, c: Caixa, opacidade: f32) -> Result<()> {
        match self.p.icones.get(n) {
            Some(Some(i)) => self.figura(i, c, opacidade),
            _ => Ok(()),
        }
    }
    /// A pincelada preta atrás dos marcadores, esticada na caixa.
    pub fn pincelada(&self, c: Caixa) {
        self.lugar(c.x, c.y, c.w / 580.0, c.h / 102.0);
        for (g, o) in &self.p.topo {
            unsafe { self.a.FillGeometry(g, self.tinta(cor(0x040506, *o)), None) };
        }
        self.normal();
    }
    /// A moldura branca do escolhido: cantos no tamanho certo e lados esticados.
    pub fn moldura(&self, c: Caixa, e: f32) {
        const L: f32 = 104.0;
        const Q: f32 = 14.0; // canto, nas medidas do desenho
        let q = Q * e;
        let trechos = |a: f32, t: f32| [(a, q, 0.0, e), (a + q, t - 2.0 * q, Q, (t - 2.0 * q) / (L - 2.0 * Q)), (a + t - q, q, L - Q, e)];
        for (i, (x, w, sx, ex)) in trechos(c.x, c.w).into_iter().enumerate() {
            for (j, (y, h, sy, ey)) in trechos(c.y, c.h).into_iter().enumerate() {
                if i == 1 && j == 1 {
                    continue;
                }
                unsafe { self.a.PushAxisAlignedClip(&Caixa::nova(x, y, w, h).r(), D2D1_ANTIALIAS_MODE_PER_PRIMITIVE) };
                self.lugar(x - sx * ex, y - sy * ey, ex, ey);
                for (g, o) in &self.p.moldura {
                    unsafe { self.a.FillGeometry(g, self.tinta(cor(0xf0eee6, *o)), None) };
                }
                self.normal();
                unsafe { self.a.PopAxisAlignedClip() };
            }
        }
    }
    /// Torre (círculo) ou presente (quadrado), com centro em (x, y). As medidas são as de ui/js/pontos.js.
    pub fn ponto(&self, p: Ponto, feito: bool, x: f32, y: f32, d: f32) {
        let e = d / 40.0;
        self.lugar(x - d / 2.0, y - d / 2.0, e, e);
        let (verde, luz) = (cor(0x3f6b33, 1.0), cor(0x8cc46c, 1.0));
        unsafe {
            match p {
                Ponto::Torre => {
                    let c = |r: f32| D2D1_ELLIPSE { point: v2(20.0, 20.0), radiusX: r, radiusY: r };
                    self.a.FillEllipse(&c(15.0), self.tinta(if feito { verde } else { cor(0x0c1013, 0.72) }));
                    self.a.DrawEllipse(&c(15.0), self.tinta(if feito { luz } else { cor(0xd7263d, 1.0) }), 3.0, None);
                    if !feito {
                        self.a.FillEllipse(&c(6.0), self.tinta(cor(0xd7263d, 1.0)));
                    }
                }
                Ponto::Presente => {
                    let q = D2D1_ROUNDED_RECT { rect: Caixa::nova(3.5, 3.5, 33.0, 33.0).r(), radiusX: 7.0, radiusY: 7.0 };
                    self.a.FillRoundedRectangle(&q, self.tinta(if feito { verde } else { cor(0x0a1822, 0.88) }));
                    self.a.DrawRoundedRectangle(&q, self.tinta(if feito { luz } else { cor(0x6cc8f2, 1.0) }), 3.0, None);
                    if !feito {
                        self.encher(Caixa::nova(11.5, 18.0, 17.0, 11.0), cor(0xd7263d, 1.0));
                        self.encher(Caixa::nova(10.0, 14.0, 20.0, 5.0), cor(0xe8475b, 1.0));
                        self.encher(Caixa::nova(18.6, 14.0, 2.8, 15.0), cor(0xf5ebeb, 1.0));
                        self.a.DrawGeometry(&self.p.lacos, self.tinta(cor(0xf5ebeb, 1.0)), 1.6, None);
                    }
                }
            }
            if feito {
                self.a.DrawGeometry(&self.p.certo, self.tinta(cor(0xf2f7ee, 1.0)), 3.6, &self.p.redonda);
            }
        }
        self.normal();
    }
    /// Marcador da pessoa: disco escuro com aro cor de osso.
    pub fn marcador(&self, n: usize, sobre: bool, x: f32, y: f32, d: f32, u: f32) -> Result<()> {
        let b = (2.0 * u).max(1.0);
        let c = |r: f32| D2D1_ELLIPSE { point: v2(x, y), radiusX: r, radiusY: r };
        unsafe {
            self.a.FillEllipse(&c(d / 2.0), self.tinta(if sobre { cor(0, 1.0) } else { cor(0x0c1013, 0.86) }));
            self.a.DrawEllipse(&c((d - b) / 2.0), self.tinta(if sobre { cor(0xffffff, 1.0) } else { cor(0xd9cfa3, 1.0) }), b, None);
        }
        let i = d - 2.0 * (b + 4.5 * u);
        self.icone(n, Caixa::nova(x - i / 2.0, y - i / 2.0, i, i), 1.0)
    }
}
