# Guia do Inboxide

[English](GUIDE.md) | **Português** | [README](README.pt-PT.md)

O Inboxide recebe e-mails de teste no seu computador. Não envia e-mails para o exterior.

- [Instalar](#instalar)
- [Preparar o Windows](#preparar-o-windows)
- [Iniciar a aplicação](#iniciar-a-aplicação)
- [Enviar um e-mail de teste](#enviar-um-e-mail-de-teste)
- [Ligar um projeto](#ligar-um-projeto)
- [Ver o e-mail como num telemóvel](#ver-o-e-mail-como-num-telemóvel)
- [Ver os anexos](#ver-os-anexos)
- [Receber notificações](#receber-notificações)
- [Fechar a janela e sair](#fechar-a-janela-e-sair)
- [Alterar as definições](#alterar-as-definições)
- [Resolver problemas](#resolver-problemas)
- [Limites desta versão](#limites-desta-versão)
- [Compilar em Linux](#compilar-em-linux)

## Instalar

A forma mais simples é [transferir](README.pt-PT.md#transferir) o instalador ou a versão portable. Não precisa do Rust.

- **Instalador:** abra o `Inboxide-Setup.exe`. Para atualizar, [saia da aplicação](#fechar-a-janela-e-sair) e abra o instalador novo. Para remover, use "Aplicações instaladas" nas definições do Windows.
- **Portable:** extraia o ficheiro ZIP e abra o `inboxide.exe`. Para atualizar, saia da aplicação e substitua os ficheiros.

As duas versões gravam as definições em `%APPDATA%\inboxide`. A desinstalação não as apaga.

As duas secções seguintes são para quem quer compilar a aplicação a partir do código.

## Preparar o Windows

1. Instale o [Rust](https://rustup.rs) 1.98 ou mais recente. Se já tem o Rust, execute `rustup update stable`.
2. Instale o [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) com a opção "Desenvolvimento para desktop com C++".
3. Verifique se o WebView2 Runtime está instalado. O Windows 11 já o inclui.

## Iniciar a aplicação

1. Abra o PowerShell na pasta do projeto.
2. Execute este comando. A primeira compilação demora alguns minutos.

```powershell
cargo run --release
```

O executável fica em `target\release\inboxide.exe`.

Antes de compilar de novo, [saia da aplicação](#fechar-a-janela-e-sair). Se ela ficar na bandeja, o Windows não deixa substituir o executável.

### Criar um atalho

O executável não precisa de outros ficheiros do projeto. Saia da aplicação e execute estes comandos na pasta do projeto. Eles copiam o executável e criam um atalho no menu Iniciar.

```powershell
cargo build --release
$pasta = "$env:LOCALAPPDATA\Programs\Inboxide"
New-Item -ItemType Directory -Force $pasta | Out-Null
Copy-Item target\release\inboxide.exe $pasta -Force

$atalho = (New-Object -ComObject WScript.Shell).CreateShortcut("$([Environment]::GetFolderPath('Programs'))\Inboxide.lnk")
$atalho.TargetPath = "$pasta\inboxide.exe"
$atalho.Save()
```

Para atualizar, saia da aplicação e execute os mesmos comandos.

## Enviar um e-mail de teste

1. Clique em "Testes", no fundo do menu lateral.
2. Clique em "Enviar" ao lado de um exemplo, ou em "Enviar todos".
3. Clique em "Ver" para abrir a mensagem recebida.

Os exemplos passam pelo servidor SMTP da aplicação.

## Ligar um projeto

Clique em "Ligar projetos", no fundo do menu lateral. A página mostra o texto certo para Laravel, Symfony, Django, Rails, Node.js, Spring Boot, .NET e Rust. Use o botão para copiar o texto.

| Campo | Valor |
| --- | --- |
| Servidor | `127.0.0.1` |
| Porta | `1025` |
| TLS | Desligado |
| Utilizador e palavra-passe | Qualquer valor, ou nenhum |

**Docker Desktop:** use o servidor `host.docker.internal`.

**WSL 2:** ative o modo mirrored, que precisa do Windows 11 22H2 ou mais recente. No ficheiro `.wslconfig`, escreva estas linhas. Depois execute `wsl --shutdown`.

```ini
[wsl2]
networkingMode=mirrored
```

## Ver o e-mail como num telemóvel

No separador "HTML", clique em "Ver em telemóvel". O e-mail aparece com 375 px de largura e usa os estilos que definiu para ecrãs pequenos. Para voltar, clique em "Ver em computador".

## Ver os anexos

1. Abra a mensagem.
2. Clique no separador "Anexos".
3. Clique no anexo. O conteúdo aparece por baixo da lista.

| Tipo | O que aparece |
| --- | --- |
| PDF | Uma página de cada vez. Use as setas para mudar de página e as lupas para mudar o tamanho. |
| Imagem | PNG, JPEG, GIF, WebP, AVIF, BMP, ICO e SVG. |
| Texto | TXT, LOG, CSV, JSON, XML, HTML (código), EML e outros. Mostra os primeiros 200 kB. |

## Receber notificações

Em Windows, a aplicação mostra uma notificação quando chega um e-mail e a janela não está à frente. Clique na notificação para abrir a mensagem. Se chegarem vários e-mails seguidos, aparece uma só notificação.

Para experimentar, abra "Definições" e clique em "Mostrar exemplo".

## Fechar a janela e sair

Em Windows, quando fecha a janela, a aplicação sai da barra de tarefas e fica na bandeja do sistema, junto ao relógio. Continua a receber e-mails e a mostrar notificações.

- Para abrir a janela, clique no ícone. Pode também abrir o Inboxide de novo pelo atalho.
- Para sair, clique com o botão direito no ícone e escolha "Sair". As mensagens desaparecem.
- Se não vir o ícone, clique na seta ao lado do relógio.

Se preferir que a aplicação termine ao fechar a janela, desligue "Continuar na bandeja do sistema" nas definições.

## Alterar as definições

Clique em "Definições", no fundo do menu lateral. A aplicação grava cada escolha imediatamente. Para a porta, clique em "Aplicar".

| Definição | Valores |
| --- | --- |
| Porta SMTP | De 1 a 65535. O servidor reinicia na nova porta e as mensagens recebidas ficam na lista. |
| Mensagens a manter | 100, 500, 1000 ou 5000. |
| Continuar na bandeja do sistema | Ligado, a menos que desative esta opção. |
| Idioma | Português ou inglês. |
| Tema | Igual ao sistema, claro ou escuro. |
| Cor de destaque | Sem cor, ou uma das 17 cores do Tailwind CSS, de Red a Rose. |
| Tom base | Neutral, Slate, Gray, Zinc, Stone, Mauve, Olive, Mist ou Taupe. |
| Notificações | Ligadas, a menos que desative esta opção. |
| Carregar conteúdo remoto | Desligado, a menos que ative esta opção. |

A secção "Sobre", no fim da página, mostra a versão, a licença e os créditos. No instalador e na versão portable, o botão "Ver licenças" abre as licenças de terceiros.

Pode também indicar a porta no arranque, com `--porta` ou com a variável `INBOXIDE_PORT`. Essa porta tem prioridade durante a sessão.

```powershell
cargo run --release -- --porta 2525
```

As definições ficam em `%APPDATA%\inboxide\definicoes.json`. Para repor os valores iniciais, saia da aplicação e apague este ficheiro. Se existir a pasta `%APPDATA%\local-mailserver`, do nome anterior da aplicação, apague-a também.

## Resolver problemas

**"Não foi possível abrir a porta 1025".** Outro programa usa a porta. Feche esse programa e clique em "Tentar de novo", ou escolha outra porta nas definições.

**O e-mail do projeto não aparece.** Confirme que o Inboxide está aberto e que a barra de estado mostra "SMTP em 127.0.0.1:1025". Envie um exemplo na página "Testes". Se o exemplo chegar, verifique o servidor, a porta e o TLS no projeto.

**As notificações não aparecem.** Clique em "Mostrar exemplo" nas definições. Se não aparecer nada, veja nas definições do Windows se as notificações do Inboxide estão ligadas e se o modo "Não incomodar" está desligado. Com a janela do Inboxide à frente, os e-mails novos não dão notificação.

**As imagens do e-mail não aparecem.** As imagens remotas ficam bloqueadas até clicar em "Carregar".

## Limites desta versão

- As mensagens ficam só em memória. Quando sai da aplicação, elas desaparecem.
- Cada mensagem pode ter até 25 MB.
- A aplicação mostra os anexos, mas não os guarda em disco.
- A aplicação não abre PDF protegidos por palavra-passe. O texto dos PDF não pode ser selecionado.
- As ligações dentro do HTML não abrem. Use o separador "Ligações".

## Compilar em Linux

Em Ubuntu 24.04, instale estas bibliotecas. Depois use os mesmos comandos `cargo`.

```bash
sudo apt install build-essential pkg-config libwebkit2gtk-4.1-dev libxdo-dev libayatana-appindicator3-dev librsvg2-dev
```
