use std::collections::HashMap;

use dioxus::prelude::*;
use dioxus_i18n::t;
use inboxide::exemplos::Exemplo;

use crate::{
    icons::{Icon, IconData, tabler},
    ui::{
        button::{Button, ButtonSize, ButtonVariant},
        card::{Card, CardContent, CardDescription, CardHeader, CardTitle},
        item::{
            Item, ItemActions, ItemContent, ItemDescription, ItemGroup, ItemMedia,
            ItemMediaVariant, ItemSeparator, ItemSize, ItemTitle,
        },
    },
};

#[derive(Clone, PartialEq)]
enum Envio {
    AEnviar,
    /// Message-ID, para abrir a mensagem que chegou.
    Recebido(String),
    Falhou(String),
}

/// Envia e-mails de exemplo pelo mesmo caminho dos projetos: SMTP em `127.0.0.1`.
#[component]
pub fn EcraTestes(
    porta: u16,
    /// Com o servidor parado, a porta pode ser de outro programa: não se envia nada.
    ativo: bool,
    onver: EventHandler<String>,
) -> Element {
    let mut envios = use_signal(HashMap::<usize, Envio>::new);
    let ocupado = envios.read().values().any(|e| *e == Envio::AEnviar);
    let mut enviar = move |indices: Vec<usize>| {
        envios
            .write()
            .extend(indices.iter().map(|i| (*i, Envio::AEnviar)));
        spawn(async move {
            for indice in indices {
                let envio = match Exemplo::TODOS[indice].enviar(porta).await {
                    Ok(id) => Envio::Recebido(id),
                    Err(erro) => Envio::Falhou(erro.to_string()),
                };
                envios.write().insert(indice, envio);
            }
        });
    };

    rsx! {
        main { class: "min-h-0 flex-1 overflow-y-auto p-6",
            div { class: "mx-auto flex max-w-3xl flex-col gap-6",
                Card {
                    CardHeader {
                        CardTitle { {t!("testes-titulo")} }
                        CardDescription { {t!("testes-ajuda")} }
                    }
                    CardContent { class: "flex flex-col gap-4",
                        ItemGroup { class: "rounded-md border",
                            for (indice, exemplo) in Exemplo::TODOS.into_iter().enumerate() {
                                Linha {
                                    key: "{indice}",
                                    exemplo,
                                    envio: envios.read().get(&indice).cloned(),
                                    bloqueado: !ativo || ocupado,
                                    onenviar: move |()| enviar(vec![indice]),
                                    onver,
                                }
                                if indice + 1 < Exemplo::TODOS.len() {
                                    ItemSeparator {}
                                }
                            }
                        }
                        Button {
                            class: "self-end",
                            disabled: !ativo || ocupado,
                            onclick: move |_| enviar((0..Exemplo::TODOS.len()).collect()),
                            Icon { data: tabler::Send }
                            {t!("testes-enviar-todos")}
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn Linha(
    exemplo: Exemplo,
    envio: Option<Envio>,
    bloqueado: bool,
    onenviar: EventHandler<()>,
    onver: EventHandler<String>,
) -> Element {
    let (icone, titulo, ajuda) = descrever(exemplo);
    rsx! {
        Item { size: ItemSize::Sm, class: "flex-nowrap",
            ItemMedia { variant: ItemMediaVariant::Icon, Icon { data: icone } }
            ItemContent { class: "min-w-0",
                ItemTitle { "{titulo}" }
                if let Some(Envio::Falhou(erro)) = &envio {
                    ItemDescription { class: "text-destructive", {t!("testes-falhou", erro: erro.clone())} }
                } else {
                    ItemDescription { "{ajuda}" }
                }
            }
            ItemActions { class: "shrink-0",
                if let Some(Envio::Recebido(id)) = envio.clone() {
                    span { class: "flex items-center gap-1 text-xs text-muted-foreground", role: "status",
                        Icon { data: tabler::Check, class: "size-4" }
                        {t!("testes-recebido")}
                    }
                    Button { variant: ButtonVariant::Ghost, size: ButtonSize::Sm, onclick: move |_| onver.call(id.clone()), {t!("testes-ver")} }
                }
                Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, disabled: bloqueado, aria_label: t!("testes-enviar-exemplo", nome: titulo.clone()), onclick: move |_| onenviar.call(()),
                    Icon { data: tabler::Send }
                    if envio == Some(Envio::AEnviar) {
                        {t!("testes-a-enviar")}
                    } else {
                        {t!("testes-enviar")}
                    }
                }
            }
        }
    }
}

fn descrever(exemplo: Exemplo) -> (IconData, String, String) {
    match exemplo {
        Exemplo::Texto => (tabler::FileText, t!("teste-texto"), t!("teste-texto-ajuda")),
        Exemplo::Html => (tabler::Code, t!("teste-html"), t!("teste-html-ajuda")),
        Exemplo::Anexos => (
            tabler::Paperclip,
            t!("teste-anexos"),
            t!("teste-anexos-ajuda"),
        ),
        Exemplo::Destinatarios => (
            tabler::Users,
            t!("teste-destinatarios"),
            t!("teste-destinatarios-ajuda"),
        ),
        Exemplo::SemAssunto => (
            tabler::MailQuestion,
            t!("teste-sem-assunto"),
            t!("teste-sem-assunto-ajuda"),
        ),
        Exemplo::Serie => (tabler::Stack2, t!("teste-serie"), t!("teste-serie-ajuda")),
    }
}
