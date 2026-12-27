# Hunt Showdown: Torres

[English: Hunt Showdown: Tower Tracker](README.md) · **Português**

Um mapa de apoio para **Hunt: Showdown 1896**. Ele mostra todas as Hunting Towers dos quatro mapas e também os presentes do evento de Natal. Você clica nos pontos por onde já passou e sempre sabe o que falta.

**[⬇ Windows (.exe)](https://github.com/gypsyredfox/Hunt-Showdown-Tower-Tracker/releases/latest/download/Hunt-Showdown-Towers.exe)** · Windows 10 e 11 · um único arquivo, sem instalação

**[⬇ Android (.apk)](https://github.com/gypsyredfox/Hunt-Showdown-Tower-Tracker/releases/latest/download/Hunt-Showdown-Towers.apk)** · Android 5 ou mais novo · [como instalar](#14-app-para-android)

![O programa no mapa DeSalle, com torres e presentes](docs/prints/pt/01-map.jpg)

## Conteúdo

1. [Baixar e abrir pela primeira vez](#1-baixar-e-abrir-pela-primeira-vez)
2. [A tela, parte por parte](#2-a-tela-parte-por-parte)
3. [Marcar torres e presentes](#3-marcar-torres-e-presentes)
4. [Filtros](#4-filtros)
5. [Contador de itens](#5-contador-de-itens)
6. [Aproximar e mover o mapa](#6-aproximar-e-mover-o-mapa)
7. [Começar uma partida nova](#7-começar-uma-partida-nova)
8. [Idiomas](#8-idiomas)
9. [Monitores e tamanho da janela](#9-monitores-e-tamanho-da-janela)
10. [Atualizações](#10-atualizações)
11. [Onde ficam os seus dados](#11-onde-ficam-os-seus-dados)
12. [Teclado e mouse](#12-teclado-e-mouse)
13. [Dúvidas e problemas](#13-dúvidas-e-problemas)
14. [App para Android](#14-app-para-android)
15. [Para desenvolvedores](#15-para-desenvolvedores)

## 1. Baixar e abrir pela primeira vez

1. Abra a [página da versão mais nova](https://github.com/gypsyredfox/Hunt-Showdown-Tower-Tracker/releases/latest).
2. Em **Assets**, clique em **`Hunt-Showdown-Towers.exe`**. Os outros arquivos não são necessários: o próprio programa usa eles para conferir as atualizações.
3. Coloque o arquivo na pasta que quiser, como Documentos ou Área de Trabalho. Evite `Arquivos de Programas`: o programa precisa poder trocar o próprio arquivo quando se atualiza.
4. Dê dois cliques nele. O programa abre direto no mapa.

Na primeira vez, o Windows pode mostrar **"O Windows protegeu o computador"**, porque o arquivo não tem assinatura digital paga. Se você baixou por esta página, clique em **Mais informações** e depois em **Executar assim mesmo**.

Dá para conferir se o download está inteiro: o arquivo `.sha256`, na mesma página, tem o código esperado. No PowerShell, na pasta do arquivo, rode o comando abaixo e compare:

```powershell
Get-FileHash .\Hunt-Showdown-Towers.exe
```

Para remover o programa, apague o arquivo e a pasta de dados descrita na [seção 11](#11-onde-ficam-os-seus-dados).

## 2. A tela, parte por parte

| Parte | O que faz |
|---|---|
| **Abas dos mapas** (em cima) | Trocam entre Lawson Delta, Stillwater Bayou, DeSalle e Mammon's Gulch. O número pequeno embaixo do nome mostra quantos pontos você já marcou naquele mapa, do total. |
| **Idioma** (no canto de cima, à direita) | Abre a lista de idiomas. |
| **Filtros** (à esquerda) | Escolhem o que aparece no mapa: torres, presentes ou os dois. |
| **Mapa** (no centro) | O mapa com o nome de cada compound e um marcador em cada torre e presente. |
| **Contador** (à direita) | Conta os itens que você coletou, separado por mapa. |
| **Neste mapa** (à direita) | O seu progresso no mapa aberto e o botão de resetar. |
| **Legenda** (à direita) | Lembra o que cada marcador significa. |

O que tem em cada mapa:

| Mapa | Torres | Presentes |
|---|---|---|
| Lawson Delta | 21 | 5 |
| Stillwater Bayou | 17 | 5 |
| DeSalle | 18 | 5 |
| Mammon's Gulch | 5 | 5 |

## 3. Marcar torres e presentes

- **Círculo vermelho:** torre por onde você ainda não passou.
- **Quadrado azul-gelo com um presente:** presente que você ainda não pegou.
- **Verde com um certo:** já foi. A torre continua redonda e o presente continua quadrado, então dá para distinguir os dois.

Clique no marcador quando passar por ele no jogo. Clicou sem querer? Clique de novo e ele volta. Passe o mouse por cima para ver uma foto real do lugar no jogo, o número do ponto e se ele já foi marcado.

![Foto do lugar de um presente no jogo](docs/prints/pt/07-photo.jpg)

Três torres ainda não têm foto: Lawson Delta 5 e DeSalle 12 e 18. Se você tiver uma, [mande em uma issue](https://github.com/gypsyredfox/Hunt-Showdown-Tower-Tracker/issues).

Quando tudo o que está na tela foi marcado, aparece o carimbo **Mapa limpo** no canto.

Tudo é salvo na hora. Você pode fechar o programa quando quiser e continuar depois.

## 4. Filtros

**Principal** mostra as torres. **Evento** mostra os presentes de Natal. Ligue um, o outro ou os dois.

Os números das abas acompanham os filtros: só com **Evento** ligado, eles contam só os presentes. Desligar um filtro esconde os marcadores, sem apagar nada.

![Só o filtro Evento ligado](docs/prints/pt/03-filter.jpg)

## 5. Contador de itens

Aperte **ESPAÇO** para somar um no contador. Serve para contar o que você achou nas torres durante a partida. Cada mapa tem o seu, e ele volta a zero com **Resetar mapa**.

A tecla funciona com a janela do programa selecionada. Ele não escuta o seu teclado enquanto você está no jogo.

Em uma janela estreita, aparece também um botão **+1**.

## 6. Aproximar e mover o mapa

- **Aproximar:** gire a roda do mouse. O mapa aproxima no ponto em que o cursor está.
- **Mover:** segure o botão esquerdo e arraste. Arrastar nunca marca uma torre sem querer.
- **Voltar ao mapa inteiro:** dê dois cliques em um lugar vazio do mapa.

Os mapas têm 2048 × 2048 pixels e os nomes dos compounds são texto, por isso continuam nítidos em qualquer zoom.

![Zoom no Stillwater Bayou](docs/prints/pt/04-zoom.jpg)

## 7. Começar uma partida nova

Clique em **Resetar mapa**. Ele limpa só o mapa aberto, e só o que os filtros estão mostrando:

- com os dois filtros ligados, limpa torres, presentes e contador;
- só com **Evento** ligado, limpa os presentes e mantém as torres e o contador.

Os outros mapas não mudam. Não dá para desfazer, então confira antes qual aba está aberta.

## 8. Idiomas

O programa abre no idioma do seu Windows, se for um dos 14 abaixo, e em inglês se não for. Para trocar, clique em **Idioma**, no canto de cima, à direita. A escolha fica lembrada.

Português (Brasil) · English · Français · Deutsch · Italiano · 日本語 · 한국어 · Polski · Русский · 简体中文 · Español · 繁體中文 · Türkçe · Українська

O nome do programa também acompanha o idioma: **Hunt Showdown: Torres** em português e **Hunt Showdown: Tower Tracker** nos outros. Os nomes dos mapas e dos compounds ficam em inglês.

![Menu de idiomas](docs/prints/pt/02-language.jpg)

Achou uma frase estranha no seu idioma? [Abra uma issue](https://github.com/gypsyredfox/Hunt-Showdown-Tower-Tracker/issues) com a correção.

## 9. Monitores e tamanho da janela

A janela se ajusta ao monitor em que está, de qualquer tamanho ou resolução. Em um monitor na vertical, o mapa fica em cima e o painel embaixo.

Você pode redimensionar a janela como quiser. O programa lembra o tamanho de cada monitor separadamente e reabre onde você deixou. Se aquele monitor não estiver mais ligado, ele abre no principal.

<img src="docs/prints/pt/05-vertical.jpg" alt="O programa em um monitor na vertical" width="480">

## 10. Atualizações

O programa procura versão nova ao abrir e a cada 30 minutos enquanto está aberto. Quando existe uma, a tela **Atualização pendente** mostra o que mudou, e é preciso atualizar para continuar usando.

Clique em **Atualizar agora**. O programa baixa a versão nova, confere se o arquivo está inteiro, troca o próprio arquivo e reabre. As suas marcações e configurações continuam.

Sem internet, o programa funciona normalmente e tenta de novo mais tarde.

![Tela de atualização](docs/prints/pt/06-update.jpg)

## 11. Onde ficam os seus dados

Tudo fica no seu computador, nesta pasta (cole na barra de endereço do Explorador de Arquivos):

```
%LOCALAPPDATA%\HuntShowdownTowers
```

| Arquivo | Conteúdo |
|---|---|
| `estado.json` | Marcações, contadores, filtros e idioma |
| `janela.json` | Posição e tamanho da janela em cada monitor |

Para guardar uma cópia do seu progresso ou levar para outro computador, feche o programa e copie o `estado.json`.

O programa não tem conta, anúncio nem rastreamento de uso. Ele só acessa a internet para procurar e baixar versões novas no GitHub.

## 12. Teclado e mouse

| Ação | Como |
|---|---|
| Marcar ou desmarcar | Clique no marcador |
| Somar no contador | ESPAÇO |
| Aproximar ou afastar | Roda do mouse |
| Mover o mapa | Segure e arraste |
| Ver o mapa inteiro | Dois cliques em um lugar vazio |
| Andar pela lista de idiomas | ↑ e ↓, Enter para escolher, Esc para fechar |

## 13. Dúvidas e problemas

**Ele mexe no jogo? Posso ser banido?**
É uma janela separada, com um mapa que você marca à mão. Ele não lê a memória nem os arquivos do jogo, não altera nada nele e não mostra onde estão os jogadores. Como é um projeto de fã, a Crytek não avaliou nem aprovou o programa.

**Ele sabe onde estou ou por quais torres passei?**
Não. Quem marca é você.

**Dá para ver por cima do jogo?**
Ele é uma janela comum, não uma sobreposição. Fica mais confortável em um segundo monitor. Com um só, alterne com Alt+Tab, de preferência com o jogo em janela sem bordas.

**Posso abrir duas janelas?**
Não. Abrir de novo traz para a frente a janela que já está aberta.

**Ele não abre, ou a janela fica em branco.**
O programa precisa do Microsoft Edge WebView2, que vem com o Windows 11 e está na maioria dos computadores com Windows 10. Se faltar, instale pela [página da Microsoft](https://developer.microsoft.com/microsoft-edge/webview2/).

**A atualização falhou.**
Confira a internet e se o programa está em uma pasta onde você pode salvar arquivos. Você também pode baixar a versão nova por esta página e trocar o arquivo antigo. O seu progresso não fica nesse arquivo, então nada se perde.

**Falta uma torre, ou ela está no lugar errado.**
[Abra uma issue](https://github.com/gypsyredfox/Hunt-Showdown-Tower-Tracker/issues) com o nome do mapa e uma imagem do lugar. Só entram torres em que dá para pegar itens.

## 14. App para Android

![O app no celular: mapa, foto de um lugar e barra de zoom](docs/prints/android/pt.jpg)

Os mesmos mapas, torres, presentes, fotos e idiomas, com a tela organizada para celular e tablet, em pé ou deitado. Funciona no Android 5 ou mais novo.

**Para instalar:**

1. No celular, abra a [página da versão mais nova](https://github.com/gypsyredfox/Hunt-Showdown-Tower-Tracker/releases/latest) e toque em **`Hunt-Showdown-Towers.apk`**, em **Assets**.
2. Abra o arquivo baixado. Na primeira vez, o Android pede para você permitir que o navegador ou o gerenciador de arquivos instale apps: permita e volte.
3. Toque em **Instalar**.

**Como usar:**

- **Toque** em uma torre ou presente para marcar. Toque de novo para desmarcar.
- **Segure o dedo** para ver a foto do lugar sem marcar.
- **Dê zoom** pela barra abaixo do mapa, com dois dedos ou com dois toques seguidos. Arraste para mover o mapa.

**As atualizações** funcionam como no Windows. Quando sai uma versão nova, o app mostra o que mudou e você toca em **Atualizar agora**. Na primeira vez, o Android pede para permitir que o app instale atualizações; depois é só confirmar a instalação. Se o app fechar, abra de novo. Seu progresso continua salvo.

O progresso fica só no celular e não é dividido com o programa do Windows. O app usa a internet apenas para procurar e baixar versões novas.

## 15. Para desenvolvedores

O programa é feito com [Tauri 2](https://tauri.app/) (Rust) e HTML, CSS e JavaScript puros.

| Caminho | Conteúdo |
|---|---|
| `src/main.rs` | Abertura, dados salvos e idioma do Windows |
| `src/janela.rs` | Tamanho e posição da janela em cada monitor |
| `src/atualizacao.rs` | Busca, download e instalação de versões novas |
| `ui/js/dados.js` | Posição de cada torre, presente e nome de compound |
| `ui/js/idiomas.js` | Textos nos 14 idiomas |
| `ui/js/app.js` | Mapa, marcadores, zoom, filtros e menus |
| `android/` | App Android: uma casca pequena em Java em volta da mesma `ui/`, mais os extras de toque em `android/www` |
| `tools/release.py` | Compila e publica uma versão (Windows e Android) |

Para compilar, você precisa do [Rust](https://rustup.rs/) e das ferramentas de C++ da Microsoft:

```powershell
cargo build --release
```

O app Android precisa de um JDK 17 ou mais novo e do Android SDK (build-tools 34, platform 34), e é compilado sem Gradle:

```bash
bash android/build.sh
```

A chave de assinatura não está neste repositório. O script cria outra para a sua compilação, então ela não serve para atualizar o app publicado.

As imagens do jogo (mapas, logo, fundo e fotos dos lugares) são da Crytek e não estão neste repositório, então o programa compilado a partir dele abre sem elas. O arquivo publicado tem tudo.

**Para adicionar ou corrigir um idioma,** edite `ui/js/idiomas.js`. Cada idioma é um bloco com as mesmas chaves.

## Aviso

Projeto de fã, sem vínculo com a Crytek. Hunt: Showdown, seus mapas, nomes e imagens pertencem à Crytek GmbH. O código está sob a [licença MIT](LICENSE), e o material de terceiros está listado em [TERCEIROS.md](TERCEIROS.md).
