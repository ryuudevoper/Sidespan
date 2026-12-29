<div align="center">

<img src="docs/imagens/sidespan.png" width="96" height="96" alt="Ícone do Sidespan">

<h1>Sidespan</h1>

<p><b>Seu celular ou tablet Android como segundo monitor do Windows, pelo cabo USB.</b></p>

<p>
<a href="https://github.com/ryuudevoper/Sidespan/actions/workflows/ci.yml"><img alt="validação contínua" src="https://img.shields.io/github/actions/workflow/status/ryuudevoper/Sidespan/ci.yml?branch=main&label=valida%C3%A7%C3%A3o%20cont%C3%ADnua&logo=github&style=flat-square"></a>
<a href="LICENSE"><img alt="MIT" src="https://img.shields.io/badge/licen%C3%A7a-MIT-1f6feb?style=flat-square"></a>
<img alt="Windows 10 / 11" src="https://img.shields.io/badge/plataforma-Windows%2010%20%7C%2011-555b66?style=flat-square">
<a href="#linux"><img alt="Linux com Wayland" src="https://img.shields.io/badge/Linux-Wayland-555b66?logo=linux&logoColor=white&style=flat-square"></a>
<img alt="Android 9+" src="https://img.shields.io/badge/Android-9%2B-3ddc84?logo=android&logoColor=white&style=flat-square">
<img alt="Rust" src="https://img.shields.io/badge/Rust-2024-b7410e?logo=rust&logoColor=white&style=flat-square">
<img alt="Kotlin" src="https://img.shields.io/badge/Kotlin-7f52ff?logo=kotlin&logoColor=white&style=flat-square">
<a href="https://github.com/ryuudevoper/Sidespan/releases/latest"><img alt="versão" src="https://img.shields.io/github/v/release/ryuudevoper/Sidespan?label=vers%C3%A3o&color=d97706&style=flat-square"></a>
</p>

<p>
<a href="https://github.com/ryuudevoper/Sidespan/releases/latest"><b>Baixar</b></a>
&nbsp;·&nbsp;
<a href="#como-usar">Como usar</a>
&nbsp;·&nbsp;
<a href="#dúvidas-comuns">Dúvidas</a>
&nbsp;·&nbsp;
<a href="#compilar">Compilar</a>
</p>

<p><b>Português</b> &nbsp;|&nbsp; <a href="README.en.md">English</a> &nbsp;|&nbsp; <a href="README.es.md">Español</a></p>

<br>
<img src="docs/imagens/sidespan-demo.gif" width="860" alt="Animação mostrando o Sidespan: o celular é ligado pelo cabo, vira segundo monitor e recebe uma janela arrastada do PC">

<p><sub>Se o Sidespan te ajudou, deixe uma estrela no repositório: é assim que mais gente encontra o projeto.</sub></p>

</div>

---

O Sidespan cria um monitor de verdade no Windows e mostra ele no celular. Dá para arrastar janelas, deixar um chat, um vídeo ou um painel aberto do lado e usar os dedos como toque. Como tudo vai pelo cabo, a qualidade do Wi-Fi não importa.

Você só mexe no programa do PC: ele encontra o aparelho, envia o que falta, abre e fecha a tela no celular. No celular aparece apenas a pergunta se pode.

Código aberto (MIT), sem conta, sem anúncio e sem coleta de dados. Em português, inglês e espanhol.

<table>
<tr>
<td width="50%"><img src="docs/imagens/encontrado.png" alt="Aparelho encontrado, com o botão Usar como monitor"></td>
<td width="50%"><img src="docs/imagens/depuracao.png" alt="Passo a passo para ligar a Depuração USB"></td>
</tr>
<tr>
<td colspan="2" align="center"><img src="docs/imagens/uso.png" width="70%" alt="Sidespan em uso com um Galaxy M52 à direita do monitor"></td>
</tr>
</table>

## O que ele faz

| Recurso | Como funciona |
|---|---|
| **Monitor de verdade** | O Windows enxerga uma segunda tela. Escolha se ela fica à esquerda, à direita, acima ou abaixo. |
| **Até 120 Hz** | 30, 60 ou 120 quadros por segundo, conforme a tela do aparelho. |
| **Resolução do aparelho** | Imagem ponto a ponto, sem faixas pretas e com texto nítido. Também em 1080p e 720p. |
| **Toque** | Os dedos viram toque no Windows: tocar, rolar, segurar e pinça. |
| **Em pé ou deitado** | A tela vertical é boa para conversas, código e documentos. |
| **Conecta sozinho** | Depois da primeira vez, basta ligar o cabo com o Sidespan aberto. |
| **Leve para jogos** | A compressão usa o circuito de vídeo da placa, separado do que desenha o jogo. |
| **Tela parada não pesa** | Sem movimento, quase nada é enviado. |
| **Adapta ao cabo** | Se o cabo não dá conta, a taxa cai sozinha para manter a resposta rápida. |

Medido num Galaxy M52 com uma Radeon RX 7600, em 1920 x 1080 a 120 Hz: cerca de 9 ms entre a captura no PC e a imagem pronta no celular, sem contar o tempo da própria tela. Em outros aparelhos o número muda.

## O que você precisa

- Windows 10 (21H2) ou 11 de 64 bits, com placa de vídeo AMD, NVIDIA ou Intel que comprima H.264 ou H.265.
- Celular ou tablet com Android 9 ou mais novo.
- Um cabo USB que passe dados. Alguns cabos de carregador só carregam.
- O [Parsec Virtual Display Driver](https://github.com/nomi-san/parsec-vdd#picking-a-driver) 0.45, que cria a tela virtual. Ele é gratuito, da Parsec, e não acompanha o Sidespan. Se faltar, o programa avisa e mostra onde baixar.
- **No Linux:** uma sessão Wayland com KDE Plasma 6.7 ou mais novo, ou GNOME 46 ou mais novo (o portal do desktop cria o monitor virtual, entrega a captura e recebe os toques), o `adb` do sistema (`android-tools` no Arch) e as bibliotecas do FFmpeg. X11 e compositores wlroots ainda não são suportados.

## Instalar

Na página [Releases](https://github.com/ryuudevoper/Sidespan/releases/latest):

| Arquivo | Para quem |
|---|---|
| `Sidespan-x.y.z-setup.exe` | Instalador com atalho no Iniciar e desinstalação pelo Windows. |
| `Sidespan-x.y.z-win-x64.zip` | Portátil: extraia a pasta e abra o `Sidespan.exe`. |

O `SHA256SUMS.txt` serve para conferir se o arquivo baixado é o mesmo que foi publicado.

Como o executável ainda não tem assinatura digital, o SmartScreen pode mostrar "O Windows protegeu o computador". Clique em "Mais informações" e em "Executar assim mesmo", ou compile você mesmo.

## Como usar

1. Ligue a **Depuração USB** no celular, uma vez só. O Sidespan mostra o caminho com os nomes dos menus da sua marca.
2. Conecte o cabo e, no celular, autorize o computador.
3. No PC, clique em **Usar como monitor**.
4. No celular, toque em **Permitir**. Marque "Sempre permitir este computador" para não perguntar de novo.

Para abrir o menu no celular durante o uso, deslize a partir da borda e toque em voltar.

Na primeira vez, o botão **Ativar** com a resolução do seu aparelho pede permissão de administrador. Ela serve só para cadastrar essa resolução no driver da tela virtual.

## Dúvidas comuns

**O celular não aparece.** Na maioria das vezes é o cabo. Teste outro, de preferência o que copia arquivos entre o celular e o PC.

**Os itens ficaram pequenos.** Em Configurações > Sistema > Tela, selecione a segunda tela e aumente a escala.

**Netflix e outros serviços aparecem pretos.** A proteção contra cópia deles impede a captura da tela. Use o app do próprio celular.

**Sai som no celular?** Não, o som continua no PC.

**Funciona por Wi-Fi ou com iPhone?** Não. O Sidespan foi feito para Android no cabo.

**O que ele deixa no celular?** Um componente de menos de 100 KB, sem ícone e sem nenhuma permissão. O botão **Remover do celular** apaga tudo.

## Segurança e privacidade

- Nada sai do cabo: o Sidespan não abre portas na rede e não se conecta à internet.
- O celular pergunta antes de virar monitor, e só aceita conexões que chegam pela Depuração USB.
- Os ajustes e a lista de aparelhos já usados ficam só no PC, em `%APPDATA%\Sidespan`.
- A Depuração USB dá acesso ao celular para computadores autorizados. Autorize só os seus e desligue a opção quando não for usar.

## Compilar

Precisa do [Rust](https://rustup.rs) e do Android SDK (de onde vem o `adb.exe`), com `ANDROID_HOME` apontando para ele.

```powershell
git clone https://github.com/ryuudevoper/Sidespan.git
cd Sidespan
.\montar.ps1
```

O resultado fica em `pronto\Sidespan`. Para compilar também o componente do celular, use `.\montar.ps1 -Android` (precisa do JDK 21).

```
pc/           programa do Windows, em Rust
  src/captura.rs        captura da tela virtual
  src/codificador.rs    compressão H.265 e H.264 na placa de vídeo
  src/transmissao.rs    ritmo, adaptação ao cabo e recuperação
  src/gerente.rs        detecção do aparelho e conexão
android/      componente do celular, em Kotlin, sem bibliotecas
instalador/   script do instalador (Inno Setup)
```

### Linux

Precisa do Rust, do `adb` (platform-tools) e das bibliotecas de desenvolvimento do PipeWire e do FFmpeg (no Arch: `pipewire libpipewire ffmpeg pkgconf clang`).

```bash
git clone https://github.com/ryuudevoper/Sidespan.git
cd Sidespan
./montar-linux.sh
./pronto/Sidespan-linux-x64/instalar.sh
```

O `instalar.sh` coloca o programa em `~/.local/bin/sidespan`, o ícone e o atalho no menu de aplicativos. O pacote também fica em `pronto/Sidespan-linux-x64.tar.gz`. No Linux, a posição do monitor virtual é escolhida pelo gerenciador de telas do desktop, e o ajuste "Em pé" troca entre paisagem e retrato. O toque funciona pelo portal do desktop; no KDE o toque vira ponteiro (clicar, arrastar e rolar com dois dedos). Por enquanto, o portal pede permissão a cada conexão e quando você muda a orientação.

## Contribuir

Bugs e sugestões são bem-vindos nas [issues](https://github.com/ryuudevoper/Sidespan/issues). Relatos de outros celulares e placas de vídeo ajudam muito. Antes de abrir um pull request, leia o [CONTRIBUTING.md](CONTRIBUTING.md). Para falhas de segurança, siga o [SECURITY.md](SECURITY.md).

## Créditos

- [Parsec Virtual Display Driver](https://github.com/nomi-san/parsec-vdd): driver da tela virtual e documentação de como usá-lo.
- [egui](https://github.com/emilk/egui) (MIT ou Apache 2.0): interface.
- [windows-rs](https://github.com/microsoft/windows-rs) (MIT ou Apache 2.0): acesso às funções do Windows.
- [Phosphor Icons](https://phosphoricons.com) (MIT): ícones.
- [Android Debug Bridge](https://developer.android.com/tools/adb): comunicação pelo cabo.
- [Murilo Mota](https://github.com/omurilomota): suporte a Linux.

## Licença

MIT. Veja [LICENSE](LICENSE). Criado por RyuuDev, distribuído por [Nyxz](https://nyxz.vip). As licenças dos componentes estão em [LICENCAS.txt](LICENCAS.txt).

## Contribuidores

<!-- contribuidores:inicio -->
<a href="https://github.com/ryuudevoper"><img src="https://avatars.githubusercontent.com/u/89826548?s=96" width="48" height="48" alt="ryuudevoper" title="ryuudevoper"></a>
<a href="https://github.com/omurilomota"><img src="https://avatars.githubusercontent.com/u/193726647?s=96" width="48" height="48" alt="omurilomota" title="omurilomota"></a>
<!-- contribuidores:fim -->
