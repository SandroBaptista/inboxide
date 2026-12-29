use dioxus::prelude::*;
use dioxus_i18n::t;

use crate::{
    app::{Caixa, Estado, Vista},
    icons::{Icon, IconData, tabler},
    ui::{
        badge::{Badge, BadgeVariant},
        separator::{Separator, SeparatorOrientation},
        sidenav::{
            Sidenav, SidenavCollapsible, SidenavContent, SidenavFooter, SidenavGroup,
            SidenavGroupContent, SidenavHeader, SidenavMenu, SidenavMenuButton, SidenavMenuItem,
            SidenavTrigger,
        },
    },
};

#[derive(Clone, Copy, PartialEq)]
pub struct Contagens {
    pub todas: usize,
    pub por_ler: usize,
    pub com_anexos: usize,
}

impl Caixa {
    pub const TODAS: [Self; 3] = [Self::Todas, Self::PorLer, Self::ComAnexos];

    pub fn nome(self) -> String {
        match self {
            Self::Todas => t!("caixa-todas"),
            Self::PorLer => t!("caixa-por-ler"),
            Self::ComAnexos => t!("caixa-com-anexos"),
        }
    }
}

#[component]
pub fn Sidebar(vista: Vista, contagens: Contagens, onescolher: EventHandler<Vista>) -> Element {
    rsx! {
        Sidenav { data_collapsible: SidenavCollapsible::Icon,
            SidenavHeader { class: "h-12 flex-row items-center gap-2 overflow-hidden px-4",
                span {
                    class: "-ml-0.5 size-5 shrink-0 [&>svg]:size-full",
                    aria_hidden: "true",
                    dangerous_inner_html: include_str!("../icones/icone-pequeno.svg"),
                }
                span { class: "truncate font-semibold group-data-[collapsible=Icon]:hidden", "Inboxide" }
            }
            SidenavContent {
                SidenavGroup {
                    SidenavGroupContent {
                        SidenavMenu {
                            for caixa in Caixa::TODAS {
                                Entrada {
                                    icone: match caixa {
                                        Caixa::Todas => tabler::Inbox,
                                        Caixa::PorLer => tabler::Mail,
                                        Caixa::ComAnexos => tabler::Paperclip,
                                    },
                                    texto: caixa.nome(),
                                    total: match caixa {
                                        Caixa::Todas => contagens.todas,
                                        Caixa::PorLer => contagens.por_ler,
                                        Caixa::ComAnexos => contagens.com_anexos,
                                    },
                                    ativa: vista == Vista::Mensagens(caixa),
                                    onclick: move |_| onescolher.call(Vista::Mensagens(caixa)),
                                }
                            }
                        }
                    }
                }
            }
            SidenavFooter {
                SidenavMenu {
                    Entrada {
                        icone: tabler::PlugConnected,
                        texto: t!("ligar-projetos"),
                        ativa: vista == Vista::Ligacao,
                        onclick: move |_| onescolher.call(Vista::Ligacao),
                    }
                    Entrada {
                        icone: tabler::Flask,
                        texto: t!("testes"),
                        ativa: vista == Vista::Testes,
                        onclick: move |_| onescolher.call(Vista::Testes),
                    }
                    Entrada {
                        icone: tabler::Settings,
                        texto: t!("definicoes"),
                        ativa: vista == Vista::Definicoes,
                        onclick: move |_| onescolher.call(Vista::Definicoes),
                    }
                }
            }
        }
    }
}

#[component]
fn Entrada(
    icone: IconData,
    texto: String,
    #[props(default)] total: usize,
    ativa: bool,
    onclick: EventHandler<MouseEvent>,
) -> Element {
    rsx! {
        SidenavMenuItem {
            SidenavMenuButton {
                class: "cursor-pointer group-data-[collapsible=Icon]:justify-center",
                title: texto.clone(),
                aria_label: texto.clone(),
                aria_current: if ativa { "page" } else { "false" },
                onclick,
                Icon { data: icone }
                span { class: "min-w-0 flex-1 truncate group-data-[collapsible=Icon]:hidden", "{texto}" }
                if total > 0 {
                    span { class: "text-xs text-muted-foreground tabular-nums group-data-[collapsible=Icon]:hidden", "{total}" }
                }
            }
        }
    }
}

/// Topo igual em todas as páginas: botão da sidebar, título e ações.
#[component]
pub fn Cabecalho(titulo: String, children: Element) -> Element {
    rsx! {
        header { class: "flex h-12 shrink-0 items-center gap-2 border-b px-4",
            SidenavTrigger { title: t!("alternar-sidebar"), Icon { data: tabler::LayoutSidebar } }
            Separator { orientation: SeparatorOrientation::Vertical, class: "mr-2 h-4" }
            h1 { class: "min-w-0 flex-1 truncate text-sm font-semibold", "{titulo}" }
            {children}
        }
    }
}

#[component]
pub fn BarraDeEstado(
    estado: Estado,
    porta: u16,
    contagens: Contagens,
    ultima: Option<String>,
) -> Element {
    let (variant, texto) = match estado {
        Estado::AIniciar => (BadgeVariant::Muted, t!("smtp-a-iniciar")),
        Estado::Ativo => (
            BadgeVariant::Success,
            t!("smtp-ativo", endereco: format!("127.0.0.1:{porta}")),
        ),
        Estado::Falhou(_) => (BadgeVariant::Destructive, t!("smtp-parado")),
    };
    rsx! {
        footer { class: "flex h-8 shrink-0 items-center gap-3 border-t bg-sidenav px-3 text-xs text-muted-foreground tabular-nums", "aria-label": t!("estado"),
            div { class: "select-text", role: "status", Badge { variant, "{texto}" } }
            span { class: "ml-auto", {t!("total-de-mensagens", total: contagens.todas)} }
            Separator { orientation: SeparatorOrientation::Vertical, class: "h-3.5" }
            span { {t!("total-por-ler", total: contagens.por_ler)} }
            if let Some(hora) = ultima {
                Separator { orientation: SeparatorOrientation::Vertical, class: "h-3.5" }
                span { class: "flex items-center gap-1",
                    Icon { data: tabler::Clock, class: "size-3.5" }
                    {t!("ultima-recebida", hora: hora)}
                }
            }
        }
    }
}
