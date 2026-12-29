# Sidebar
caixa-todas = All
caixa-por-ler = Unread
caixa-com-anexos = With attachments
ligar-projetos = Connect projects
definicoes = Settings
alternar-sidebar = Show or collapse the menu

# Status bar
estado = Server status
smtp-a-iniciar = Starting SMTP
smtp-ativo = SMTP on { $endereco }
smtp-parado = SMTP stopped
total-de-mensagens = { $total ->
    [one] 1 message
   *[other] { $total } messages
}
total-por-ler = { $total } unread
ultima-recebida = Last at { $hora }

# Port error
porta-ocupada = Could not open port { $porta }
porta-ocupada-ajuda = Close the program that uses it, or choose another port in the settings. Details: { $erro }
tentar-de-novo = Try again

# List
mensagens = Messages
pesquisar = Search
apagar-tudo = Delete all
sem-resultados = No message matches the search.
caixa-vazia = There are no messages here.
por-ler = Unread
para-destinatario = To: { $destinatario }

# No open message
a-espera = Waiting for email
a-espera-ajuda = Point your application to server 127.0.0.1, port { $porta }, without TLS. Any user name and password will work.
escolha-mensagem = Choose a message
escolha-mensagem-ajuda = Its content appears here.

# Message
mensagem-aberta = Open message
sem-assunto = (no subject)
campo-de = From
campo-para = To
campo-cc = Cc
campo-bcc = Bcc
campo-recebida = Received
apagar = Delete
separador-texto = Text
separador-ligacoes = Links ({ $total })
separador-anexos = Attachments ({ $total })
separador-fonte = Source
remoto-bloqueado = Remote content is blocked.
carregar = Load
conteudo-html = HTML content of the message
ver-em-telemovel = View as phone
ver-em-computador = View as desktop
sem-texto = This message has no text version.
texto-cortado = Only the first { $tamanho } are shown.

# Attachments
sem-nome = (no name)
sem-previa = There is no preview for this file type.
imagem-invalida = This image could not be displayed.
pdf-a-carregar = Opening the PDF
pdf-protegido = This PDF is password protected.
pdf-invalido = This PDF could not be opened.
pdf-pagina = Page { $pagina } of { $total }
pagina-anterior = Previous page
pagina-seguinte = Next page
reduzir = Zoom out
ampliar = Zoom in

# Settings
def-servidor = Server
def-porta = SMTP port
def-porta-ajuda = The server only accepts connections from this computer.
def-porta-forcada = This session uses port { $porta }, given at startup. The saved port applies when you start without that option.
def-porta-invalida = Enter a number from 1 to 65535.
def-aplicar = Apply
def-maximo = Messages to keep
def-maximo-ajuda = The oldest go first. Messages disappear when you exit the application.
def-bandeja = Keep running in the system tray
def-bandeja-ajuda = When you close the window, Inboxide keeps receiving emails. To exit, right-click the icon next to the clock.
bandeja-abrir = Open Inboxide
bandeja-sair = Exit
def-aparencia = Appearance
def-idioma = Language
def-tema = Theme
tema-sistema = Same as system
tema-claro = Light
tema-escuro = Dark
def-cor = Accent color
def-cor-ajuda = A Tailwind CSS color for buttons, links and selection.
def-cor-nenhuma = No color
def-tom = Base tone
def-tom-ajuda = The Tailwind CSS grays for the background, lines and text.
def-notificacoes = Notifications
def-notificar = Notify when an email arrives
def-notificar-ajuda = Shows a Windows notification when this window is not in front. Click it to open the message.
def-experimentar = Try it
def-experimentar-ajuda = If nothing appears, check the notifications and Do not disturb in the Windows settings.
def-experimentar-botao = Show example
def-experimentar-erro = Windows refused the notification: { $erro }
notif-varias = { $total } new emails
notif-exemplo = Example Shop
notif-exemplo-texto = This is a sample notification from Inboxide.
def-privacidade = Privacy
def-remoto = Load remote content
def-remoto-ajuda = Shows network images right away. The sender may learn that you opened the message.
def-sobre = About
def-versao = Version { $versao }. Open source, under the MIT license.
def-creditos = Components and icons
def-licencas = Third-party licenses
def-licencas-ajuda = The software included in Inboxide and its licenses.
def-licencas-sem-ficheiro = The full list comes with the installer and the portable version.
def-licencas-botao = View licenses
def-licencas-erro = Could not open the licenses: { $erro }
def-erro-guardar = Could not save the settings: { $erro }

# Connect projects
ver-testes = Send a test email
ver-ligacao = See how to connect a project
lig-titulo = Connect your projects
lig-ajuda = Use these values in the project that sends email. Messages stay in this application and do not reach the recipient.
lig-local = Where the project runs
lig-local-computador = On this computer
lig-wsl = WSL 2 only reaches this server in mirrored mode (Windows 11 22H2 or later). In the .wslconfig file, in the [wsl2] section, write networkingMode=mirrored. Then run wsl --shutdown.
lig-servidor = Server
lig-porta = Port
lig-cifra = Encryption (TLS/SSL)
lig-cifra-valor = None
lig-credenciais = User name and password
lig-credenciais-valor = Empty, or any value
lig-projeto = Project type
copiar = Copy
copiado = Copied

# Testes
testes = Tests
testes-titulo = Send sample emails
testes-ajuda = The emails go through this app's SMTP server, like the ones from your projects. Nothing leaves this computer.
testes-enviar = Send
testes-enviar-exemplo = Send: { $nome }
testes-enviar-todos = Send all
testes-a-enviar = Sending
testes-recebido = Received
testes-ver = View
testes-falhou = Sending failed: { $erro }
teste-texto = Text only
teste-texto-ajuda = An access code, with no HTML version.
teste-html = HTML
teste-html-ajuda = A link to confirm the account and a remote image.
teste-anexos = Attachments
teste-anexos-ajuda = A PDF, an image and a text file.
teste-destinatarios = Several recipients
teste-destinatarios-ajuda = Two in To, one in Cc and one in Bcc.
teste-sem-assunto = No subject
teste-sem-assunto-ajuda = An email with the subject missing.
teste-serie = Ten in a row
teste-serie-ajuda = Ten notifications, to see the list with more messages.
