"""Publica uma versão nova do Hunt Showdown: Tower Tracker como release do GitHub (o atualizador do programa a encontra).

  python tools/release.py 1.2.0 "o que mudou"
  python tools/release.py 1.2.0 --notes-file notas.md
  acrescente --dry-run para só compilar e conferir (nada é enviado)
  python tools/release.py --apk --notes-file notas.md
      só o app Android, na versão atual: compila e troca o APK da versão já publicada
      (suba o APK_REV em android/build.sh antes; o programa de PC não recebe aviso)

As notas aparecem na janela obrigatória de atualização ("O que mudou"):
uma linha por item, começando com "- ". Primeiro em português; depois, se quiser,
uma parte para cada idioma da interface, aberta por uma linha "---en---", "---es---" etc.
Quem usa um idioma sem parte própria lê a parte em inglês.

Toda versão publicada precisa de uma imagem mostrando o que mudou: o arquivo .webp de mesmo nome
das notas (.notas/1.2.0.md -> .notas/1.2.0.webp), até 45 KB e sem texto preso a um idioma. Ela vai
dentro do versao.json e aparece na tela de atualização do Windows e do Android.

Toda versão publicada é obrigatória para quem já tem o programa.

Lê o .env (ignorado pelo Git, veja .env.example): GH_PUBLISH_ACCOUNT, GH_DEFAULT_ACCOUNT,
GIT_AUTHOR_NAME, GIT_AUTHOR_EMAIL, BUILD_DIR, PERSONAL_WORDS e, opcional, COPY_EXE_TO.

Passos: versão no Cargo.toml e no tauri.conf.json -> copia o código para BUILD_DIR
(o Tauri grava o caminho do projeto no EXE) -> cargo build --release lá, com
--remap-path-prefix -> procura PERSONAL_WORDS no EXE (para se achar) -> EXE e
.sha256 em target/dist -> android/build.sh compila e assina o APK -> commit (os hooks conferem de novo), tag, push e release.
"""
import base64
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import time
import urllib.request
import zipfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from check_personal import load_env, scan, words  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent
ASSET = "Hunt-Showdown-Towers.exe"  # não mudar: as versões já instaladas procuram este nome
APK = "Hunt-Showdown-Towers.apk"  # idem, no app Android
REPO = "Hunt-Showdown-Tower-Tracker"
IMAGEM = ""  # demonstração do que mudou, lida em main()
SYNC_FILES = ["build.rs", "Cargo.toml", "Cargo.lock", "tauri.conf.json"]
SYNC_DIRS = ["src", "ui", "icons", "capabilities", "vendor", "fontes"]
# o programa é só visual: nada disto pode existir no EXE (simular teclas, entrar em outro programa ou ler a memória dele)
PROIBIDAS = ["SendInput", "keybd_event", "mouse_event", "ReadProcessMemory", "WriteProcessMemory", "VirtualAllocEx",
             "CreateRemoteThread", "SetWindowsHookEx", "QueueUserAPC", "AttachThreadInput", "NtCreateThreadEx", "DebugActiveProcess"]


def run(cmd, cwd=ROOT, env=None, check=True):
    print("$", " ".join(cmd))
    r = subprocess.run(cmd, cwd=cwd, env=env)
    if check and r.returncode:
        sys.exit(f"falhou ({r.returncode}): {cmd[0]} {cmd[1] if len(cmd) > 1 else ''}")
    return r.returncode


def set_version(v):
    ct = ROOT / "Cargo.toml"
    ct.write_text(re.sub(r'(?m)^version = "[^"]*"', f'version = "{v}"', ct.read_text(encoding="utf-8"), count=1), encoding="utf-8")
    tc = ROOT / "tauri.conf.json"
    j = json.loads(tc.read_text(encoding="utf-8"))
    j["version"] = v
    tc.write_text(json.dumps(j, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")


def sync_build_dir(build: Path):
    build.mkdir(parents=True, exist_ok=True)
    want = set()
    rels = SYNC_FILES + [p.relative_to(ROOT).as_posix() for d in SYNC_DIRS for p in (ROOT / d).rglob("*") if p.is_file()]
    for rel in rels:
        want.add(rel)
        s, t = ROOT / rel, build / rel
        if not t.exists() or t.stat().st_size != s.stat().st_size or t.stat().st_mtime < s.stat().st_mtime:
            t.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(s, t)
    for d in SYNC_DIRS:
        for p in (build / d).rglob("*"):
            if p.is_file() and p.relative_to(build).as_posix() not in want:
                p.unlink()


def bash():
    """O bash do Git (o "bash" solto do Windows pode ser o do WSL)."""
    git = shutil.which("git")
    for p in [Path(git).resolve().parents[1] / "bin" / "bash.exe", Path(git).resolve().parents[2] / "bin" / "bash.exe"] if git else []:
        if p.exists():
            return str(p)
    return "bash"


def compilar_apk(ver, pt, traducoes, ws, dist, env_file):
    """APK assinado, o .sha256 e o versao-android.json que o app instalado lê. Devolve os arquivos da release."""
    run([bash(), "android/build.sh"])
    apk = ROOT / "android" / "Hunt Showdown - Towers.apk"
    data = apk.read_bytes()
    with zipfile.ZipFile(apk) as z:
        if scan(data, ws) or any(scan(z.read(n), ws) for n in z.namelist()):
            sys.exit("o APK tem dado pessoal; nada foi publicado")
    info = json.loads((ROOT / "android" / "out" / "versao.json").read_text(encoding="utf-8"))
    if not info["versao"].startswith(ver + "."):
        sys.exit(f"o APK saiu com a versão {info['versao']}, e não {ver}")
    sha = hashlib.sha256(data).hexdigest()
    shutil.copy2(apk, dist / APK)
    (dist / f"{APK}.sha256").write_text(f"{sha}  {APK}\n", encoding="ascii")
    (dist / "versao-android.json").write_text(json.dumps({**info, "release": ver, "notas": pt, "traducoes": traducoes, "sha256": sha, "tamanho": len(data), "imagem": IMAGEM}, ensure_ascii=False, indent=1), encoding="utf-8")
    print("APK limpo:", info["versao"], len(data), "bytes, sha256", sha)
    if env_file.get("COPY_EXE_TO"):
        shutil.copy2(apk, Path(env_file["COPY_EXE_TO"]).with_name("Hunt Showdown - Towers.apk"))
        print("APK copiado para a pasta do programa")
    return [str(dist / n) for n in (APK, f"{APK}.sha256", "versao-android.json")]


def esperar_download(url, sha):
    """Ao trocar um arquivo de mesmo nome, o GitHub ainda entrega o antigo por um ou dois minutos."""
    certos = 0
    for _ in range(60):
        try:
            with urllib.request.urlopen(url, timeout=60) as r:
                certos = certos + 1 if hashlib.sha256(r.read()).hexdigest() == sha else 0
        except OSError:
            certos = 0
        if certos == 4:
            return
        time.sleep(5)
    sys.exit("o GitHub ainda entrega o APK antigo; rode de novo em alguns minutos (o aviso aos apps não foi enviado)")


def main():
    a = sys.argv[1:]
    so_apk = "--apk" in a
    if so_apk:
        a.remove("--apk")
        a.insert(0, re.search(r'(?m)^version = "([^"]*)"', (ROOT / "Cargo.toml").read_text(encoding="utf-8")).group(1))
    if not a or not re.fullmatch(r"\d+\.\d+\.\d+", a[0]):
        sys.exit(__doc__)
    ver, dry = a[0], "--dry-run" in a
    if "--notes-file" in a:
        notes = Path(a[a.index("--notes-file") + 1]).read_text(encoding="utf-8").strip()
    else:
        rest = [x for x in a[1:] if not x.startswith("--")]
        notes = rest[0] if rest else ""
    if not notes.strip():
        sys.exit("escreva o que mudou: as notas aparecem para todo mundo na janela de atualização")
    # regra: nenhuma atualização sai sem mostrar em imagem o que mudou
    foto = Path(a[a.index("--notes-file") + 1]).with_suffix(".webp") if "--notes-file" in a else None
    if not foto or not foto.is_file():
        sys.exit(f"falta a imagem do que mudou ({foto or 'use --notes-file'}); ela aparece na tela de atualização")
    dados = foto.read_bytes()
    if dados[:4] != b"RIFF" or dados[8:12] != b"WEBP" or len(dados) > 45 * 1024:
        sys.exit(f"a imagem do que mudou precisa ser webp de até 45 KB ({foto.name}: {len(dados) // 1024} KB)")
    if scan(dados, words(load_env())):
        sys.exit("a imagem do que mudou tem dado pessoal")
    global IMAGEM
    IMAGEM = "data:image/webp;base64," + base64.b64encode(dados).decode("ascii")
    pedacos = re.split(r"(?m)^---([A-Za-z-]+)---\s*$", notes)
    pt, traducoes = pedacos[0].strip(), {k: t.strip() for k, t in zip(pedacos[1::2], pedacos[2::2])}
    env_file = load_env()
    need = ["GH_PUBLISH_ACCOUNT", "GH_DEFAULT_ACCOUNT", "GIT_AUTHOR_NAME", "GIT_AUTHOR_EMAIL", "BUILD_DIR", "PERSONAL_WORDS"]
    miss = [k for k in need if not env_file.get(k)]
    if miss:
        sys.exit("faltando no .env: " + ", ".join(miss))
    ws = words(env_file)
    if scan(notes.encode("utf-8"), ws):
        sys.exit("as notas da versão têm dado pessoal")

    # commits, notas e textos do repositório só citam a conta que publica
    if re.search(r"(?i)co-authored-by|generated with", notes):
        sys.exit("as notas não podem citar ferramentas nem coautores")

    dist = ROOT / "target" / "dist"
    dist.mkdir(parents=True, exist_ok=True)
    set_version(ver)
    arquivos = compilar_apk(ver, pt, traducoes, ws, dist, env_file)
    if not so_apk:
        arquivos = compilar_exe(ver, pt, traducoes, ws, dist, env_file) + arquivos
    if dry:
        print("--dry-run: parei antes do GitHub")
        return

    run(["git", "config", "user.name", env_file["GIT_AUTHOR_NAME"]])
    run(["git", "config", "user.email", env_file["GIT_AUTHOR_EMAIL"]])
    run(["git", "add", "-A"])
    run(["git", "commit", "-q", "-m", f"Hunt Showdown: Tower Tracker {ver}{' (Android)' if so_apk else ''}\n\n{pt}"], check=False)
    if run(["git", "diff", "--cached", "--quiet"], check=False):
        sys.exit("o commit foi recusado (veja o aviso acima); nada foi enviado")
    log = subprocess.run(["git", "log", "--format=%an%n%ae%n%cn%n%B"], cwd=ROOT, capture_output=True, text=True, encoding="utf-8").stdout
    if re.search(r"(?i)co-authored-by|generated with", log):
        sys.exit("algum commit cita um coautor; nada foi enviado")
    if not so_apk:
        run(["git", "tag", "-f", f"v{ver}"])
    pub = env_file["GH_PUBLISH_ACCOUNT"]
    repo = f"{pub}/{REPO}"
    run(["gh", "auth", "switch", "-h", "github.com", "-u", pub])
    try:
        run(["git", "push", "origin", "main"])
        if so_apk:
            # o APK vai antes do aviso: quem consultar no meio da troca não recebe um código que não confere
            for f in arquivos:
                if f.endswith("versao-android.json"):
                    esperar_download(f"https://github.com/{repo}/releases/download/v{ver}/{APK}", hashlib.sha256((dist / APK).read_bytes()).hexdigest())
                run(["gh", "release", "upload", f"v{ver}", f, "-R", repo, "--clobber"])
        else:
            run(["git", "push", "-f", "origin", f"v{ver}"])
            run(["gh", "release", "create", f"v{ver}", *arquivos, "-R", repo, "--title", f"Hunt Showdown: Tower Tracker {ver}",
                 "--notes", "\n\n".join(x for x in (traducoes.get("en"), pt) if x), "--latest"])
    finally:
        run(["gh", "auth", "switch", "-h", "github.com", "-u", env_file["GH_DEFAULT_ACCOUNT"]], check=False)
    print(f"publicado: https://github.com/{repo}/releases/tag/v{ver}")


def compilar_exe(ver, pt, traducoes, ws, dist, env_file):
    build = Path(env_file["BUILD_DIR"])
    home = str(Path.home())
    # o rustc usa o último prefixo que casa: do mais geral para o mais específico
    flags = [f"--remap-path-prefix={home}=C:\\home", f"--remap-path-prefix={home}\\.cargo=C:\\cargo",
             f"--remap-path-prefix={home}\\.rustup=C:\\rustup", f"--remap-path-prefix={build}=C:\\src"]
    sync_build_dir(build)
    env = dict(os.environ, CARGO_ENCODED_RUSTFLAGS="\x1f".join(flags))
    env.pop("CARGO_TARGET_DIR", None)
    run(["cargo", "build", "--release"], cwd=build, env=env)
    exe = build / "target" / "release" / "hunt-towers.exe"
    data = exe.read_bytes()
    if scan(data, ws):
        sys.exit("o EXE tem dado pessoal; nada foi publicado")
    achadas = [f for f in PROIBIDAS if f.encode() in data]
    if achadas:
        sys.exit(f"o EXE tem função que mexe em outro programa: {achadas}; nada foi publicado")
    print("EXE limpo:", len(data), "bytes")

    shutil.copy2(exe, dist / ASSET)
    sha = hashlib.sha256(data).hexdigest()
    (dist / f"{ASSET}.sha256").write_text(f"{sha}  {ASSET}\n", encoding="ascii")
    print("sha256", sha)
    # o programa instalado lê este arquivo para saber que existe versão nova
    (dist / "versao.json").write_text(json.dumps({"versao": ver, "notas": pt, "traducoes": traducoes, "sha256": sha, "tamanho": len(data), "imagem": IMAGEM}, ensure_ascii=False, indent=1), encoding="utf-8")
    if env_file.get("COPY_EXE_TO"):
        try:
            shutil.copy2(exe, env_file["COPY_EXE_TO"])
            print("copiado para COPY_EXE_TO")
        except OSError as e:
            print("AVISO: não copiei para COPY_EXE_TO (programa aberto?):", e)
    return [str(dist / n) for n in (ASSET, f"{ASSET}.sha256", "versao.json")]


if __name__ == "__main__":
    main()
