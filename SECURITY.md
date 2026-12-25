# Segurança

## Como informar

Não abra issue pública. Use **Security › Report a vulnerability** no GitHub ([formulário privado](https://github.com/ryuudevoper/Sidespan/security/advisories/new)) com:

- a versão do Sidespan, do Windows e do Android;
- o que a falha permite fazer;
- os passos para reproduzir.

## Versões cobertas

Só a versão mais recente recebe correções.

## O que já é feito

- PC e celular conversam só pelo cabo, através do ADB. Nenhum dos dois abre porta de rede para isso.
- O componente Android recusa conexões que não venham da Depuração USB e pergunta à pessoa antes de mostrar a tela de um computador novo.
- O componente Android não pede nenhuma permissão.
- O Sidespan roda sem privilégios de administrador. A única exceção é cadastrar a resolução do aparelho no driver da tela virtual, que só acontece com um clique e com o aviso do Windows.
