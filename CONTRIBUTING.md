# Contribuir com o Sidespan

Obrigado pelo interesse. Issues e pull requests podem vir em português, inglês ou espanhol.

## Princípios

- **Quem usa só mexe no PC.** O celular recebe o componente, a pergunta de confirmação e mais nada.
- **Resposta rápida antes de tudo.** Quando o cabo não dá conta, pule quadros antes de comprimir e baixe a taxa. Nunca acumule atraso.
- **Nada sai do cabo.** Sem portas de rede, sem internet, sem permissões no Android.
- **Texto simples.** Cada mensagem diz o que aconteceu e o que fazer, nos três idiomas (função `t` em `pc/src/idioma.rs` e pastas `values` no Android).
- **Interface sóbria.** Animações curtas, respeitando a opção de animações do Windows, tudo acessível pelo teclado e nenhum estado indicado só por cor.

## Como enviar uma mudança

1. Abra uma issue antes de mudanças grandes, para combinar a ideia.
2. Crie um branch a partir da `main`.
3. Compile com `.\montar.ps1` e use com um aparelho de verdade.
4. Abra o pull request explicando o que muda, como conferiu e em qual celular e placa de vídeo.

## Onde fica cada coisa

| Para mexer em | Onde |
|---|---|
| Detecção do aparelho e conexão | `pc/src/gerente.rs`, `pc/src/adb.rs` |
| Monitor virtual | `pc/src/tela_virtual.rs`, `pc/src/modo_exato.rs` |
| Captura e compressão | `pc/src/captura.rs`, `pc/src/gpu.rs`, `pc/src/codificador.rs` |
| Ritmo e adaptação ao cabo | `pc/src/transmissao.rs` |
| Toque | `pc/src/toque.rs`, `Dedos.kt` |
| Interface | `pc/src/ui.rs`, `pc/src/pecas.rs`, `pc/src/tema.rs` |
| Conversa entre PC e celular | `pc/src/protocolo.rs` e `Protocolo.kt`, que mudam juntos |

Ao mudar o componente Android, aumente `versionCode` em `android/app/build.gradle.kts` e `VERSAO_APP` em `pc/src/gerente.rs`. O `pc/recursos/sidespan.apk` do repositório é o assinado da versão oficial; quem publica a versão é que o atualiza.

Ao contribuir, você concorda que o seu código seja distribuído sob a licença MIT do projeto.
