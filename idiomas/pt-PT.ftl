# Sidebar
caixa-todas = Todas
caixa-por-ler = Por ler
caixa-com-anexos = Com anexos
ligar-projetos = Ligar projetos
definicoes = Definições
alternar-sidebar = Mostrar ou recolher o menu

# Barra de estado
estado = Estado do servidor
smtp-a-iniciar = A iniciar o SMTP
smtp-ativo = SMTP em { $endereco }
smtp-parado = SMTP parado
total-de-mensagens = { $total ->
    [one] 1 mensagem
   *[other] { $total } mensagens
}
total-por-ler = { $total } por ler
ultima-recebida = Última às { $hora }

# Erro ao abrir a porta
porta-ocupada = Não foi possível abrir a porta { $porta }
porta-ocupada-ajuda = Feche o programa que a usa, ou escolha outra porta nas definições. Detalhe: { $erro }
tentar-de-novo = Tentar de novo

# Lista
mensagens = Mensagens
pesquisar = Pesquisar
apagar-tudo = Apagar tudo
sem-resultados = Nenhuma mensagem corresponde à pesquisa.
caixa-vazia = Não há mensagens aqui.
por-ler = Por ler
para-destinatario = Para: { $destinatario }

# Sem mensagem aberta
a-espera = À espera de e-mails
a-espera-ajuda = Configure a sua aplicação com o servidor 127.0.0.1, a porta { $porta } e sem TLS. Qualquer utilizador e palavra-passe servem.
escolha-mensagem = Escolha uma mensagem
escolha-mensagem-ajuda = O conteúdo aparece aqui.

# Mensagem
mensagem-aberta = Mensagem aberta
sem-assunto = (sem assunto)
campo-de = De
campo-para = Para
campo-cc = Cc
campo-bcc = Bcc
campo-recebida = Recebida
apagar = Apagar
separador-texto = Texto
separador-ligacoes = Ligações ({ $total })
separador-anexos = Anexos ({ $total })
separador-fonte = Fonte
remoto-bloqueado = O conteúdo remoto está bloqueado.
carregar = Carregar
conteudo-html = Conteúdo HTML da mensagem
ver-em-telemovel = Ver em telemóvel
ver-em-computador = Ver em computador
sem-texto = Esta mensagem não tem versão em texto.
texto-cortado = Só aparecem os primeiros { $tamanho }.

# Anexos
sem-nome = (sem nome)
sem-previa = Não há pré-visualização para este tipo de ficheiro.
imagem-invalida = Não foi possível mostrar esta imagem.
pdf-a-carregar = A abrir o PDF
pdf-protegido = Este PDF está protegido por palavra-passe.
pdf-invalido = Não foi possível abrir este PDF.
pdf-pagina = Página { $pagina } de { $total }
pagina-anterior = Página anterior
pagina-seguinte = Página seguinte
reduzir = Reduzir
ampliar = Ampliar

# Definições
def-servidor = Servidor
def-porta = Porta SMTP
def-porta-ajuda = O servidor só aceita ligações deste computador.
def-porta-forcada = Esta sessão usa a porta { $porta }, indicada no arranque. A porta guardada aplica-se quando iniciar sem essa opção.
def-porta-invalida = Escreva um número de 1 a 65535.
def-aplicar = Aplicar
def-maximo = Mensagens a manter
def-maximo-ajuda = As mais antigas saem primeiro. As mensagens desaparecem quando sai da aplicação.
def-bandeja = Continuar na bandeja do sistema
def-bandeja-ajuda = Ao fechar a janela, o Inboxide continua a receber e-mails. Para sair, clique com o botão direito no ícone, junto ao relógio.
bandeja-abrir = Abrir o Inboxide
bandeja-sair = Sair
def-aparencia = Aparência
def-idioma = Idioma
def-tema = Tema
tema-sistema = Igual ao sistema
tema-claro = Claro
tema-escuro = Escuro
def-cor = Cor de destaque
def-cor-ajuda = Uma cor do Tailwind CSS para botões, ligações e seleção.
def-cor-nenhuma = Sem cor
def-tom = Tom base
def-tom-ajuda = Os cinzentos do Tailwind CSS para o fundo, as linhas e o texto.
def-notificacoes = Notificações
def-notificar = Avisar quando chega um e-mail
def-notificar-ajuda = Mostra uma notificação do Windows quando esta janela não está à frente. Clique nela para abrir a mensagem.
def-experimentar = Experimentar
def-experimentar-ajuda = Se não aparecer nada, veja as notificações e o modo Não incomodar nas definições do Windows.
def-experimentar-botao = Mostrar exemplo
def-experimentar-erro = O Windows recusou a notificação: { $erro }
notif-varias = { $total } e-mails novos
notif-exemplo = Loja de Exemplo
notif-exemplo-texto = Esta é uma notificação de exemplo do Inboxide.
def-privacidade = Privacidade
def-remoto = Carregar conteúdo remoto
def-remoto-ajuda = Mostra logo as imagens da rede. O remetente pode saber que abriu a mensagem.
def-sobre = Sobre
def-versao = Versão { $versao }. Código aberto, com licença MIT.
def-creditos = Componentes e ícones
def-licencas = Licenças de terceiros
def-licencas-ajuda = Lista do software incluído no Inboxide e as respetivas licenças.
def-licencas-sem-ficheiro = A lista completa acompanha o instalador e a versão portable.
def-licencas-botao = Ver licenças
def-licencas-erro = Não foi possível abrir as licenças: { $erro }
def-erro-guardar = Não foi possível guardar as definições: { $erro }

# Ligar projetos
ver-testes = Enviar um e-mail de teste
ver-ligacao = Ver como ligar um projeto
lig-titulo = Ligar os seus projetos
lig-ajuda = Use estes valores no projeto que envia e-mails. As mensagens ficam nesta aplicação e não chegam ao destinatário.
lig-local = Onde corre o projeto
lig-local-computador = Neste computador
lig-wsl = O WSL 2 só chega a este servidor em modo mirrored (Windows 11 22H2 ou mais recente). No ficheiro .wslconfig, na secção [wsl2], escreva networkingMode=mirrored. Depois execute wsl --shutdown.
lig-servidor = Servidor
lig-porta = Porta
lig-cifra = Cifra (TLS/SSL)
lig-cifra-valor = Nenhuma
lig-credenciais = Utilizador e palavra-passe
lig-credenciais-valor = Vazios, ou qualquer valor
lig-projeto = Tipo de projeto
copiar = Copiar
copiado = Copiado

# Testes
testes = Testes
testes-titulo = Enviar e-mails de exemplo
testes-ajuda = Os e-mails passam pelo servidor SMTP desta aplicação, como os dos seus projetos. Nada sai deste computador.
testes-enviar = Enviar
testes-enviar-exemplo = Enviar: { $nome }
testes-enviar-todos = Enviar todos
testes-a-enviar = A enviar
testes-recebido = Recebido
testes-ver = Ver
testes-falhou = O envio falhou: { $erro }
teste-texto = Só texto
teste-texto-ajuda = Um código de acesso, sem versão HTML.
teste-html = HTML
teste-html-ajuda = Uma ligação para confirmar a conta e uma imagem remota.
teste-anexos = Anexos
teste-anexos-ajuda = Um PDF, uma imagem e um ficheiro de texto.
teste-destinatarios = Vários destinatários
teste-destinatarios-ajuda = Dois em Para, um em Cc e um em Bcc.
teste-sem-assunto = Sem assunto
teste-sem-assunto-ajuda = Um e-mail com o assunto em falta.
teste-serie = Dez de seguida
teste-serie-ajuda = Dez notificações, para ver a lista com mais mensagens.
