use std::{collections::HashSet, net::Ipv4Addr, rc::Rc};

use dioxus::prelude::*;
use dioxus_i18n::t;
use inboxide::{
    definicoes::{Idioma, Tema},
    limites::TEXTO_VISIVEL,
    mensagem::{Mensagem, documento_isolado, tem_conteudo_remoto},
    smtp,
};
use time::{OffsetDateTime, macros::format_description};
use tokio::{net::TcpListener, sync::mpsc::unbounded_channel};

use crate::{
    OPCOES,
    anexos::Anexos,
    bandeja::usar_bandeja,
    barras::{BarraDeEstado, Cabecalho, Contagens, Sidebar},
    ecra_definicoes::EcraDefinicoes,
    ecra_ligacao::EcraLigacao,
    ecra_testes::EcraTestes,
    icons::{Icon, tabler},
    instancia::usar_instancia,
    notificacoes::{Aviso, usar_notificacoes},
    preferencias::{Preferencias, usar_preferencias},
    ui::{
        alert::{Alert, AlertDescription, AlertTitle, AlertVariant},
        button::{Button, ButtonSize, ButtonVariant},
        empty::{
            Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyMediaVariant,
            EmptyTitle,
        },
        input::InputType,
        input_group::{InputGroup, InputGroupAddon, InputGroupInput},
        item::{Item, ItemContent, ItemDescription, ItemGroup, ItemHeader, ItemSize, ItemTitle},
        separator::{Separator, SeparatorOrientation},
        sidenav::{SidenavInset, SidenavWrapper},
        tabs::{Tabs, TabsContent, TabsList, TabsTrigger, use_separador_ativo},
    },
};

#[derive(Clone, PartialEq)]
pub enum Estado {
    AIniciar,
    Ativo,
    Falhou(String),
}

#[derive(Clone, Copy, PartialEq)]
pub enum Caixa {
    Todas,
    PorLer,
    ComAnexos,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Vista {
    Mensagens(Caixa),
    Ligacao,
    Testes,
    Definicoes,
}

#[component]
pub fn App() -> Element {
    let preferencias = usar_preferencias();
    usar_bandeja(preferencias);
    usar_instancia();
    let definicoes = preferencias.valor;
    let mut mensagens = use_signal(Vec::<Rc<Mensagem>>::new);
    let mut lidas = use_signal(HashSet::<u64>::new);
    let mut selecionada = use_signal(|| None::<u64>);
    let mut pesquisa = use_signal(String::new);
    // Aqui, e não na mensagem, para se manter ao passar de uma mensagem para outra.
    let telemovel = use_signal(|| false);
    let mut estado = use_signal(|| Estado::AIniciar);
    let mut vista = use_signal(|| Vista::Mensagens(Caixa::Todas));
    // Fora do servidor: ao mudar de porta, as mensagens antigas ficam e os números não se repetem.
    let mut ultimo_id = use_signal(|| 0);

    let mut abrir = move |id: Option<u64>| {
        lidas.write().extend(id);
        selecionada.set(id);
        pesquisa.set(String::new());
        vista.set(Vista::Mensagens(Caixa::Todas));
    };
    let avisos = usar_notificacoes(preferencias, move |id| {
        // Pode já não existir, se a apagou entretanto.
        let existe = mensagens.peek().iter().any(|m| m.id == id);
        abrir(existe.then_some(id));
    });

    let mut servidor = use_future(move || {
        let avisos = avisos.clone();
        async move {
            estado.set(Estado::AIniciar);
            let porta = preferencias.porta();
            // Só localhost: outras máquinas da rede não conseguem ligar-se.
            let listener = match TcpListener::bind((Ipv4Addr::LOCALHOST, porta)).await {
                Ok(listener) => listener,
                Err(erro) => return estado.set(Estado::Falhou(erro.to_string())),
            };
            let (tx, mut rx) = unbounded_channel();
            tokio::spawn(smtp::servir(listener, tx));
            estado.set(Estado::Ativo);

            while let Some(recebida) = rx.recv().await {
                ultimo_id += 1;
                let nova = Rc::new(Mensagem::ler(
                    *ultimo_id.peek(),
                    OffsetDateTime::now_utc(),
                    recebida,
                ));
                let _ = avisos.send(Aviso {
                    id: nova.id,
                    de: nova.de.clone(),
                    assunto: assunto(&nova),
                });
                mensagens.write().insert(0, nova);
                aplicar_limite(mensagens, lidas, definicoes.peek().maximo_de_mensagens);
            }
        }
    });

    let porta = preferencias.porta();
    let contagens = {
        let (mensagens, lidas) = (mensagens.read(), lidas.read());
        Contagens {
            todas: mensagens.len(),
            por_ler: mensagens.len() - lidas.len(),
            com_anexos: mensagens.iter().filter(|m| !m.anexos.is_empty()).count(),
        }
    };
    let total = contagens.todas;
    let ultima = mensagens.read().first().map(|m| hora(m.recebida_em));
    let aberta = selecionada().and_then(|id| mensagens.read().iter().find(|m| m.id == id).cloned());
    // "sistema" deixa a escolha ao Windows, através de prefers-color-scheme.
    let tema = match definicoes.read().tema {
        Tema::Sistema => "sistema",
        Tema::Claro => "light",
        Tema::Escuro => "dark",
    };

    let apagar_tudo = move |_| {
        mensagens.write().clear();
        lidas.write().clear();
        selecionada.set(None);
    };

    rsx! {
        div {
            class: "{tema} flex h-full flex-col bg-background text-sm text-foreground",
            "data-cor": <&str>::from(definicoes.read().cor),
            "data-tom": <&str>::from(definicoes.read().tom),
            SidenavWrapper {
                class: "min-h-0 flex-1",
                default_open: !definicoes.peek().sidebar_recolhida,
                onchange: move |aberta: bool| preferencias.alterar(|d| d.sidebar_recolhida = !aberta),
                Sidebar { vista: vista(), contagens, onescolher: move |nova| vista.set(nova) }
                SidenavInset { class: "min-h-0 min-w-0",
                    match vista() {
                        Vista::Definicoes => rsx! {
                            Cabecalho { titulo: t!("definicoes") }
                        },
                        Vista::Ligacao => rsx! {
                            Cabecalho { titulo: t!("ligar-projetos") }
                        },
                        Vista::Testes => rsx! {
                            Cabecalho { titulo: t!("testes") }
                        },
                        Vista::Mensagens(caixa) => rsx! {
                            Cabecalho { titulo: caixa.nome(),
                                Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, disabled: total == 0, onclick: apagar_tudo,
                                    Icon { data: tabler::Trash }
                                    {t!("apagar-tudo")}
                                }
                            }
                        },
                    }
                    if let Estado::Falhou(erro) = estado() {
                        div { class: "shrink-0 border-b p-4",
                            Alert { variant: AlertVariant::Destructive,
                                Icon { data: tabler::AlertTriangle, class: "size-4" }
                                AlertTitle { {t!("porta-ocupada", porta: porta.to_string())} }
                                AlertDescription { {t!("porta-ocupada-ajuda", erro: erro)} }
                                div { class: "mt-3",
                                    Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, class: "text-foreground", onclick: move |_| servidor.restart(),
                                        Icon { data: tabler::Refresh }
                                        {t!("tentar-de-novo")}
                                    }
                                }
                            }
                        }
                    }
                    match vista() {
                        Vista::Definicoes => rsx! {
                            EcraDefinicoes {
                                onporta: move |porta| {
                                    preferencias.alterar(|d| d.porta = porta);
                                    servidor.restart();
                                },
                                onmaximo: move |maximo| {
                                    preferencias.alterar(|d| d.maximo_de_mensagens = maximo);
                                    aplicar_limite(mensagens, lidas, maximo);
                                },
                            }
                        },
                        Vista::Ligacao => rsx! {
                            EcraLigacao { porta }
                        },
                        Vista::Testes => rsx! {
                            EcraTestes {
                                porta,
                                ativo: estado() == Estado::Ativo,
                                onver: move |id: String| {
                                    // Pode já não existir, se a apagou entretanto.
                                    let chegou = mensagens.peek().iter().find(|m| m.fonte.contains(&id)).map(|m| m.id);
                                    abrir(chegou);
                                },
                            }
                        },
                        Vista::Mensagens(caixa) => {
                            let visiveis: Vec<_> = mensagens
                                .read()
                                .iter()
                                .filter(|m| match caixa {
                                    Caixa::Todas => true,
                                    // A mensagem aberta fica na lista, para não fugir ao ser lida.
                                    Caixa::PorLer => !lidas.read().contains(&m.id) || selecionada() == Some(m.id),
                                    Caixa::ComAnexos => !m.anexos.is_empty(),
                                })
                                .filter(|m| m.corresponde(&pesquisa.read()))
                                .cloned()
                                .collect();
                            rsx! {
                                main { class: "flex min-h-0 min-w-0 flex-1",
                                    section { class: "flex w-80 shrink-0 flex-col", "aria-label": t!("mensagens"),
                                        div { class: "border-b p-3",
                                            InputGroup {
                                                InputGroupInput {
                                                    r#type: InputType::Search,
                                                    class: "text-sm",
                                                    placeholder: t!("pesquisar"),
                                                    value: pesquisa.peek().clone(),
                                                    oninput: move |e: FormEvent| pesquisa.set(e.value()),
                                                }
                                                InputGroupAddon { Icon { data: tabler::Search, class: "size-4" } }
                                            }
                                        }
                                        div { class: "min-h-0 flex-1 overflow-y-auto p-2",
                                            ItemGroup { class: "gap-1",
                                                for msg in visiveis.iter().cloned() {
                                                    LinhaDaLista {
                                                        key: "{msg.id}",
                                                        lida: lidas.read().contains(&msg.id),
                                                        ativa: selecionada() == Some(msg.id),
                                                        onabrir: move |id| {
                                                            lidas.write().insert(id);
                                                            selecionada.set(Some(id));
                                                        },
                                                        msg,
                                                    }
                                                }
                                            }
                                            if visiveis.is_empty() && total > 0 {
                                                p { class: "p-4 text-center text-muted-foreground",
                                                    if pesquisa.read().trim().is_empty() {
                                                        {t!("caixa-vazia")}
                                                    } else {
                                                        {t!("sem-resultados")}
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    Separator { orientation: SeparatorOrientation::Vertical }
                                    section { class: "flex min-w-0 flex-1 flex-col", "aria-label": t!("mensagem-aberta"),
                                        if let Some(msg) = aberta {
                                            // A chave repõe o separador e a opção de conteúdo remoto em cada mensagem.
                                            Leitura {
                                                key: "{msg.id}",
                                                telemovel,
                                                onapagar: move |id| {
                                                    mensagens.write().retain(|m| m.id != id);
                                                    lidas.write().remove(&id);
                                                    selecionada.set(None);
                                                },
                                                msg,
                                            }
                                        } else {
                                            Empty { class: "m-6 flex-1",
                                                EmptyHeader {
                                                    EmptyMedia { variant: EmptyMediaVariant::Icon, Icon { data: tabler::Inbox } }
                                                    if total == 0 {
                                                        EmptyTitle { {t!("a-espera")} }
                                                        EmptyDescription { {t!("a-espera-ajuda", porta: porta.to_string())} }
                                                    } else {
                                                        EmptyTitle { {t!("escolha-mensagem")} }
                                                        EmptyDescription { {t!("escolha-mensagem-ajuda")} }
                                                    }
                                                }
                                                if total == 0 {
                                                    EmptyContent {
                                                        Button { size: ButtonSize::Sm, onclick: move |_| vista.set(Vista::Testes),
                                                            {t!("ver-testes")}
                                                        }
                                                        Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, onclick: move |_| vista.set(Vista::Ligacao),
                                                            {t!("ver-ligacao")}
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            BarraDeEstado { estado: estado(), porta, contagens, ultima }
        }
    }
}

/// Retira as mensagens mais antigas acima do limite.
fn aplicar_limite(
    mut mensagens: Signal<Vec<Rc<Mensagem>>>,
    mut lidas: Signal<HashSet<u64>>,
    maximo: usize,
) {
    if mensagens.peek().len() > maximo {
        for antiga in mensagens.write().drain(maximo..) {
            lidas.write().remove(&antiga.id);
        }
    }
}

#[component]
fn LinhaDaLista(msg: Rc<Mensagem>, lida: bool, ativa: bool, onabrir: EventHandler<u64>) -> Element {
    let id = msg.id;
    let peso = if lida { "font-normal" } else { "font-semibold" };
    let destinatario = msg
        .para
        .first()
        .or(msg.bcc.first())
        .cloned()
        .unwrap_or_default();
    rsx! {
        Item { size: ItemSize::Xs, class: "flex-nowrap", atual: ativa, onclick: move |_| onabrir.call(id),
            ItemContent { class: "min-w-0 gap-0.5",
                ItemHeader {
                    if !lida {
                        span { class: "size-2 shrink-0 rounded-full bg-info", role: "img", "aria-label": t!("por-ler") }
                    }
                    ItemTitle { class: "min-w-0 flex-1 {peso}", span { class: "truncate", "{msg.de}" } }
                    span { class: "shrink-0 text-xs text-muted-foreground tabular-nums", {hora(msg.recebida_em)} }
                }
                ItemHeader {
                    ItemTitle { class: "min-w-0 flex-1 {peso}", span { class: "truncate", {assunto(&msg)} } }
                    if !msg.anexos.is_empty() {
                        Icon { data: tabler::Paperclip, class: "size-3.5 shrink-0 text-muted-foreground" }
                    }
                }
                ItemDescription { class: "line-clamp-1 text-xs", {t!("para-destinatario", destinatario: destinatario)} }
            }
        }
    }
}

#[component]
fn Leitura(msg: Rc<Mensagem>, telemovel: Signal<bool>, onapagar: EventHandler<u64>) -> Element {
    let id = msg.id;
    let definicoes = use_context::<Preferencias>().valor;
    let idioma = definicoes.read().idioma;
    let mut remoto = use_signal(|| definicoes.peek().conteudo_remoto);
    let anexo = use_signal(|| 0);
    let inicial = if msg.html.is_some() { "html" } else { "texto" };
    let (fonte, cortada) = inicio(&msg.fonte, TEXTO_VISIVEL);
    let painel = "min-h-0 overflow-auto";

    rsx! {
        div { class: "flex shrink-0 items-start gap-4 border-b p-4",
            div { class: "min-w-0 flex-1 select-text",
                h2 { class: "mb-2 text-lg font-semibold break-words", {assunto(&msg)} }
                dl { class: "grid grid-cols-[auto_1fr] gap-x-3 gap-y-0.5 break-words",
                    Campo { nome: t!("campo-de"), valor: msg.de.clone() }
                    Campo { nome: t!("campo-para"), valor: msg.para.join(", ") }
                    Campo { nome: t!("campo-cc"), valor: msg.cc.join(", ") }
                    Campo { nome: t!("campo-bcc"), valor: msg.bcc.join(", ") }
                    Campo { nome: t!("campo-recebida"), valor: "{data(msg.recebida_em)} ({tamanho(msg.tamanho, idioma)})" }
                }
            }
            Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, onclick: move |_| onapagar.call(id),
                Icon { data: tabler::Trash }
                {t!("apagar")}
            }
        }
        Tabs { default_value: inicial, class: "min-h-0 flex-1 gap-0",
            div { class: "flex shrink-0 flex-wrap items-center justify-between gap-2 border-b px-4 py-2",
                TabsList {
                    if msg.html.is_some() {
                        TabsTrigger { value: "html", class: "px-3", "HTML" }
                    }
                    TabsTrigger { value: "texto", class: "px-3", {t!("separador-texto")} }
                    if !msg.ligacoes.is_empty() {
                        TabsTrigger { value: "ligacoes", class: "px-3", {t!("separador-ligacoes", total: msg.ligacoes.len())} }
                    }
                    if !msg.anexos.is_empty() {
                        TabsTrigger { value: "anexos", class: "px-3", {t!("separador-anexos", total: msg.anexos.len())} }
                    }
                    TabsTrigger { value: "fonte", class: "px-3", {t!("separador-fonte")} }
                }
                BotaoTelemovel { telemovel }
            }
            if let Some(html) = &msg.html {
                TabsContent { value: "html", class: "min-h-0",
                    div { class: "flex h-full flex-col",
                        if !remoto() && tem_conteudo_remoto(html) {
                            div { class: "flex shrink-0 items-center gap-3 border-b bg-muted px-4 py-2",
                                p { class: "flex-1 text-muted-foreground", {t!("remoto-bloqueado")} }
                                Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, onclick: move |_| remoto.set(true), {t!("carregar")} }
                            }
                        }
                        // sandbox vazio: sem scripts, formulários, janelas novas nem acesso à aplicação.
                        // A chave força um documento novo quando a política muda.
                        div { class: if telemovel() { "flex min-h-0 flex-1 items-center justify-center bg-surface p-4" } else { "flex min-h-0 flex-1" },
                            for permitir in [remoto()] {
                                iframe {
                                    key: "{permitir}",
                                    // 375 por 667 px: um telemóvel pequeno, o caso mais apertado.
                                    class: if telemovel() { "h-full max-h-[667px] w-[375px] max-w-full rounded-lg bg-white shadow-md ring-1 ring-border" } else { "h-full w-full bg-white" },
                                    title: t!("conteudo-html"),
                                    "sandbox": "",
                                    "srcdoc": documento_isolado(html, permitir),
                                }
                            }
                        }
                    }
                }
            }
            TabsContent { value: "texto", class: painel,
                if let Some(texto) = &msg.texto {
                    pre { class: "p-4 font-sans whitespace-pre-wrap break-words select-text", "{texto}" }
                } else {
                    p { class: "p-4 text-muted-foreground", {t!("sem-texto")} }
                }
            }
            TabsContent { value: "ligacoes", class: painel,
                ul { class: "flex flex-col gap-2 p-4",
                    for url in msg.ligacoes.iter() {
                        // O Dioxus abre ligações externas no browser do sistema.
                        li { a { class: "break-all text-info underline underline-offset-4", href: "{url}", "{url}" } }
                    }
                }
            }
            if !msg.anexos.is_empty() {
                // Adiado: um PDF só é desenhado quando este separador abre.
                TabsContent { value: "anexos", class: "min-h-0", adiado: true,
                    Anexos { msg: msg.clone(), aberto: anexo }
                }
            }
            TabsContent { value: "fonte", class: painel,
                if cortada {
                    p { class: "border-b bg-muted px-4 py-2 text-muted-foreground", {t!("texto-cortado", tamanho: tamanho(TEXTO_VISIVEL, idioma))} }
                }
                pre { class: "p-4 font-mono text-xs whitespace-pre-wrap break-all select-text", "{fonte}" }
            }
        }
    }
}

/// Alterna o HTML entre a largura da janela e a de um telemóvel.
#[component]
fn BotaoTelemovel(telemovel: Signal<bool>) -> Element {
    if use_separador_ativo()() != "html" {
        return rsx! {};
    }
    let (icone, texto) = if telemovel() {
        (tabler::DeviceDesktop, t!("ver-em-computador"))
    } else {
        (tabler::DeviceMobile, t!("ver-em-telemovel"))
    };
    rsx! {
        Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, onclick: move |_| telemovel.toggle(),
            Icon { data: icone }
            "{texto}"
        }
    }
}

#[component]
fn Campo(nome: String, valor: String) -> Element {
    if valor.is_empty() {
        return rsx! {};
    }
    rsx! {
        dt { class: "text-muted-foreground", "{nome}" }
        dd { class: "min-w-0", "{valor}" }
    }
}

fn assunto(msg: &Mensagem) -> String {
    if msg.assunto.is_empty() {
        t!("sem-assunto")
    } else {
        msg.assunto.clone()
    }
}

fn local(instante: OffsetDateTime) -> OffsetDateTime {
    OPCOES
        .get()
        .map_or(instante, |o| instante.to_offset(o.fuso))
}

fn hora(instante: OffsetDateTime) -> String {
    local(instante)
        .format(format_description!("[hour]:[minute]"))
        .unwrap_or_default()
}

fn data(instante: OffsetDateTime) -> String {
    local(instante)
        .format(format_description!(
            "[day]/[month]/[year] [hour]:[minute]:[second]"
        ))
        .unwrap_or_default()
}

pub fn tamanho(bytes: usize, idioma: Idioma) -> String {
    let texto = match bytes {
        0..1_000 => format!("{bytes} B"),
        // Até 999,95 kB, para que 999 999 bytes não saiam como "1000,0 kB".
        1_000..999_950 => format!("{:.1} kB", bytes as f64 / 1e3),
        _ => format!("{:.1} MB", bytes as f64 / 1e6),
    };
    match idioma {
        Idioma::Portugues => texto.replace('.', ","),
        Idioma::Ingles => texto,
    }
}

/// Primeiros bytes do texto, sem cortar um carácter a meio.
pub fn inicio(texto: &str, limite: usize) -> (&str, bool) {
    if texto.len() <= limite {
        return (texto, false);
    }
    let fim = (0..=limite)
        .rev()
        .find(|i| texto.is_char_boundary(*i))
        .unwrap_or(0);
    (&texto[..fim], true)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn escreve_tamanhos_em_cada_idioma() {
        for (bytes, portugues, ingles) in [
            (999, "999 B", "999 B"),
            (1_500, "1,5 kB", "1.5 kB"),
            (999_999, "1,0 MB", "1.0 MB"),
        ] {
            assert_eq!(tamanho(bytes, Idioma::Portugues), portugues);
            assert_eq!(tamanho(bytes, Idioma::Ingles), ingles);
        }
    }
}
