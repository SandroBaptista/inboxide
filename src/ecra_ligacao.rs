use dioxus::prelude::*;
use dioxus_i18n::t;
use inboxide::ligacao::{Local, Projeto};

use crate::{
    copiar::BotaoCopiar,
    ecra_definicoes::Escolha,
    icons::{Icon, IconData, tabler},
    ui::{
        alert::{Alert, AlertDescription},
        card::{Card, CardContent, CardDescription, CardHeader, CardTitle},
        field::FieldGroup,
        item::{Item, ItemActions, ItemContent, ItemGroup, ItemSeparator, ItemSize, ItemTitle},
    },
};

/// O que configurar noutros projetos para os e-mails chegarem aqui, já com a porta em uso.
#[component]
pub fn EcraLigacao(porta: u16) -> Element {
    let mut local = use_signal(|| 0usize);
    let mut projeto = use_signal(|| 0usize);
    let onde = Local::TODOS[local()];
    let qual = Projeto::TODOS[projeto()];
    let servidor = onde.servidor();
    let configuracao = qual.configuracao(servidor, porta);

    rsx! {
        main { class: "min-h-0 flex-1 overflow-y-auto p-6",
            div { class: "mx-auto flex max-w-3xl flex-col gap-6",
                Card {
                    CardHeader {
                        CardTitle { {t!("lig-titulo")} }
                        CardDescription { {t!("lig-ajuda")} }
                    }
                    CardContent { class: "flex flex-col gap-6",
                        FieldGroup {
                            Escolha {
                                id: "local",
                                titulo: t!("lig-local"),
                                opcoes: Local::TODOS
                                    .iter()
                                    .map(|l| match l {
                                        Local::EsteComputador => t!("lig-local-computador"),
                                        Local::Docker => "Docker Desktop".to_owned(),
                                        Local::Wsl => "WSL 2".to_owned(),
                                    })
                                    .collect::<Vec<_>>(),
                                icones: Local::TODOS.map(icone_do_local).to_vec(),
                                atual: local(),
                                onescolher: move |indice| local.set(indice),
                            }
                        }
                        if onde == Local::Wsl {
                            Alert {
                                Icon { data: tabler::AlertTriangle, class: "size-4" }
                                AlertDescription { {t!("lig-wsl")} }
                            }
                        }
                        ItemGroup { class: "rounded-md border",
                            Valor { nome: t!("lig-servidor"), valor: servidor, copiavel: true }
                            ItemSeparator {}
                            Valor { nome: t!("lig-porta"), valor: porta.to_string(), copiavel: true }
                            ItemSeparator {}
                            Valor { nome: t!("lig-cifra"), valor: t!("lig-cifra-valor") }
                            ItemSeparator {}
                            Valor { nome: t!("lig-credenciais"), valor: t!("lig-credenciais-valor") }
                        }
                        FieldGroup {
                            Escolha {
                                id: "projeto",
                                titulo: t!("lig-projeto"),
                                opcoes: Projeto::TODOS.iter().map(|p| p.nome().to_owned()).collect::<Vec<_>>(),
                                icones: Projeto::TODOS.map(icone_do_projeto).to_vec(),
                                atual: projeto(),
                                onescolher: move |indice| projeto.set(indice),
                            }
                        }
                        div { class: "overflow-hidden rounded-md border",
                            div { class: "flex items-center justify-between gap-2 border-b bg-muted py-1 pr-1 pl-4",
                                code { class: "truncate font-mono text-xs text-muted-foreground", "{qual.ficheiro()}" }
                                // A chave repõe o ícone quando o texto muda.
                                for texto in [configuracao.clone()] {
                                    BotaoCopiar { key: "{texto}", texto }
                                }
                            }
                            pre { class: "overflow-x-auto p-4 font-mono text-xs leading-relaxed select-text", "{configuracao}" }
                        }
                    }
                }
            }
        }
    }
}

fn icone_do_local(local: Local) -> IconData {
    match local {
        Local::EsteComputador => tabler::DeviceDesktop,
        Local::Docker => tabler::BrandDocker,
        Local::Wsl => tabler::BrandUbuntu,
    }
}

fn icone_do_projeto(projeto: Projeto) -> IconData {
    match projeto {
        Projeto::Laravel => tabler::BrandLaravel,
        Projeto::Symfony => tabler::BrandSymfony,
        Projeto::Django | Projeto::DjangoAntigo => tabler::BrandDjango,
        // O Tabler não tem os logótipos do Rails e do Spring: um rubi e uma folha.
        Projeto::Rails => tabler::Diamond,
        Projeto::SpringBoot => tabler::Leaf,
        Projeto::Nodemailer => tabler::BrandNodejs,
        Projeto::DotNet => tabler::BrandCSharp,
        Projeto::Rust => tabler::BrandRust,
    }
}

#[component]
fn Valor(nome: String, #[props(into)] valor: String, #[props(default)] copiavel: bool) -> Element {
    rsx! {
        Item { size: ItemSize::Xs, class: "min-h-12 flex-nowrap",
            ItemContent { ItemTitle { "{nome}" } }
            if copiavel {
                ItemActions {
                    code { class: "font-mono text-sm select-text", "{valor}" }
                    for valor in [valor] {
                        BotaoCopiar { key: "{valor}", texto: valor }
                    }
                }
            } else {
                ItemActions { class: "text-muted-foreground", "{valor}" }
            }
        }
    }
}
