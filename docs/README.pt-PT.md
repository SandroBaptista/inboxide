# Inboxide

[English](README.md) | **Português**

Aplicação desktop que recebe e-mails de teste por SMTP em `127.0.0.1:1025` e os mostra numa janela.
Não reencaminha nada. Feita com Dioxus 0.7 e componentes copiados do [rust/ui](https://github.com/rust-ui/ui).

![Janela do Inboxide com uma mensagem aberta](images/window.pt-PT.png)

- Mostra o HTML, o texto, as ligações, os anexos (PDF, imagens e texto) e a fonte de cada mensagem.
- Dá a configuração pronta para Laravel, Symfony, Django, Rails, Node.js, Spring Boot, .NET e Rust.
- Mostra o HTML com a largura de um computador ou de um telemóvel.
- Continua a receber na bandeja do sistema quando fecha a janela, e mostra notificações do Windows.
- Permite escolher o tema, a cor de destaque e o tom base, com as cores do Tailwind CSS.
- Tem uma página com e-mails de exemplo, para experimentar sem outro projeto.

As mensagens ficam só em memória e o servidor só aceita ligações do próprio computador.

## Transferir

Para Windows de 64 bits:

- **[Instalador](https://github.com/SandroBaptista/inboxide/releases/latest/download/Inboxide-Setup.exe)**: cria um atalho no menu Iniciar e um desinstalador. Não precisa de permissões de administrador.
- **[Portable](https://github.com/SandroBaptista/inboxide/releases/latest/download/Inboxide-portable.zip)**: extraia o ficheiro ZIP e abra o `inboxide.exe`.

A [página das versões](https://github.com/SandroBaptista/inboxide/releases/latest) mostra as alterações. Os ficheiros não têm assinatura digital, por isso o Windows pode mostrar um aviso do SmartScreen.

## Compilar

Em Windows precisa do [Rust](https://rustup.rs) 1.98 ou mais recente, do Visual Studio Build Tools com a opção
"Desenvolvimento para desktop com C++" e do WebView2, que o Windows 11 já inclui.

```
cargo run --release                          # iniciar
cargo run --release -- --porta 2525          # noutra porta (ou INBOXIDE_PORT)
cargo run --example enviar_teste             # enviar os e-mails da página "Testes"
cargo test                                   # testes do servidor e da leitura de mensagens
```

Veja no [guia](GUIDE.pt-PT.md) a instalação, as definições e a resolução de problemas.

## Estrutura

- `src/smtp.rs`: servidor SMTP (sem TLS, aceita qualquer credencial).
- `src/mensagem.rs`: leitura MIME, ligações, anexos e isolamento do HTML.
- `src/definicoes.rs`: definições, gravadas em `%APPDATA%\inboxide\definicoes.json`.
- `src/ligacao.rs`: configurações de exemplo para outros projetos, mostradas na página "Ligar projetos" (`src/ecra_ligacao.rs`).
- `src/limites.rs`: limites fixos da aplicação. `src/notificacoes.rs`: notificações do Windows.
- `src/bandeja.rs`: ícone na bandeja do sistema. `src/instancia.rs`: impede duas aplicações abertas na mesma porta.
- `src/exemplos.rs`: e-mails de exemplo da página "Testes" (`src/ecra_testes.rs`).
- `src/pdf.rs`: desenha páginas de PDF em PNG com a crate `hayro`.
- `src/app.rs`: janela, lista e leitura. `src/barras.rs`: sidebar e barra de estado. `src/anexos.rs`: pré-visualização.
  `src/ecra_definicoes.rs`: ecrã de definições. `src/copiar.rs`: botão de copiar. `src/preferencias.rs`: liga as definições à janela.
- `icones/`: ícone da aplicação. `build.rs` põe o `icone.ico` no `.exe`; `icone-pequeno.svg` é a versão até 32 px.
- `instalador/`: script do instalador (NSIS) e lista de licenças de terceiros. O `.github/workflows/publicar.yml` cria e publica os dois ficheiros.
- `idiomas/`: textos em Fluent, usados com `dioxus-i18n`. Uma chave nova tem de entrar em todos os ficheiros; `cargo test` verifica.
- `src/icons/`: ícones Tabler (MIT), gerados pela ferramenta [dioxus-iconify](https://crates.io/crates/dioxus-iconify).
  Para juntar outro: `cargo install dioxus-iconify` e `dioxus-iconify add tabler:star`.
- `src/ui/`: componentes do rust/ui (MIT). As alterações face ao original estão assinaladas no código.
- `assets/tailwind.css`: gerado a partir de `tailwind.css` e incluído no executável. Só precisa de o gerar
  de novo se mudar classes: `dx serve` fá-lo sozinho, ou `npx @tailwindcss/cli -i tailwind.css -o assets/tailwind.css --minify`
  (com `npm i tailwindcss @tailwindcss/cli` feito antes).

## Licença

O Inboxide usa a licença [MIT](../LICENSE). Inclui código de terceiros, também com licença MIT:

- componentes do [rust/ui](https://github.com/rust-ui/ui): [licença](../src/ui/LICENSE-rust-ui);
- ícones do [Tabler Icons](https://github.com/tabler/tabler-icons): [licença](../src/icons/LICENSE-tabler).

O Inboxide não tem ligação à Rust Foundation.
