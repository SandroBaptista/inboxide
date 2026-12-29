//! O `t!` só falha em execução. Estes testes apanham antes uma chave esquecida.

use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
};

use dioxus_i18n::fluent::FluentResource;
use inboxide::{
    definicoes::Idioma,
    traducoes::{INGLES, PORTUGUES, textos},
};

/// Chaves e variáveis de um ficheiro `.ftl`.
fn chaves(fonte: &str) -> BTreeMap<String, BTreeSet<String>> {
    if let Err((_, erros)) = FluentResource::try_new(fonte.to_owned()) {
        panic!("{erros:?}");
    }
    let mut chaves = BTreeMap::<String, BTreeSet<String>>::new();
    let mut atual = String::new();
    for linha in fonte.lines().filter(|l| !l.starts_with('#')) {
        if let Some((chave, _)) = linha.split_once(" = ")
            && !linha.starts_with(' ')
        {
            atual = chave.to_owned();
            assert!(
                chaves.insert(atual.clone(), BTreeSet::new()).is_none(),
                "{chave} repetida"
            );
        }
        for resto in linha.split('$').skip(1) {
            let variavel = resto.split(' ').next().unwrap().to_owned();
            chaves.get_mut(&atual).unwrap().insert(variavel);
        }
    }
    chaves
}

#[test]
fn os_idiomas_tem_as_mesmas_chaves_e_variaveis() {
    assert_eq!(chaves(PORTUGUES), chaves(INGLES));
}

#[test]
fn todas_as_chaves_usadas_existem() {
    let existentes = chaves(PORTUGUES);
    let mut usadas = BTreeSet::new();
    for ficheiro in fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/src")).unwrap() {
        let caminho = ficheiro.unwrap().path();
        if caminho.extension().is_some_and(|e| e == "rs") {
            let codigo = fs::read_to_string(&caminho).unwrap();
            for (inicio, marca) in codigo.match_indices("t!(\"") {
                // `format!("` também acaba em `t!("`.
                if codigo[..inicio].ends_with(|c: char| c.is_alphanumeric()) {
                    continue;
                }
                let resto = &codigo[inicio + marca.len()..];
                let (chave, resto) = resto.split_once('"').unwrap();
                let variaveis = existentes
                    .get(chave)
                    .unwrap_or_else(|| panic!("falta a chave {chave}"));
                let chamada = resto.split(['\n', '}']).next().unwrap();
                for variavel in variaveis {
                    assert!(
                        chamada.contains(&format!("{variavel}: ")),
                        "falta ${variavel} em {chave}"
                    );
                }
                usadas.insert(chave.to_owned());
            }
        }
    }
    let sobram: Vec<_> = existentes.keys().filter(|c| !usadas.contains(*c)).collect();
    assert!(sobram.is_empty(), "chaves sem uso: {sobram:?}");
}

#[test]
fn escreve_plurais_e_valores_sem_caracteres_invisiveis() {
    let traduzir = |idioma, chave: &str, variavel, valor: &str| {
        let textos = textos(idioma);
        let mut argumentos = dioxus_i18n::fluent::FluentArgs::new();
        match valor.parse::<usize>() {
            Ok(numero) => argumentos.set(variavel, numero),
            Err(_) => argumentos.set(variavel, valor),
        }
        let modelo = textos.get_message(chave).unwrap().value().unwrap();
        textos
            .format_pattern(modelo, Some(&argumentos), &mut vec![])
            .into_owned()
    };
    let total = "total-de-mensagens";
    for (idioma, numero, esperado) in [
        (Idioma::Portugues, "0", "0 mensagens"),
        (Idioma::Portugues, "1", "1 mensagem"),
        (Idioma::Portugues, "1500", "1500 mensagens"),
        (Idioma::Ingles, "0", "0 messages"),
        (Idioma::Ingles, "1", "1 message"),
    ] {
        assert_eq!(traduzir(idioma, total, "total", numero), esperado);
    }
    assert_eq!(
        traduzir(
            Idioma::Portugues,
            "smtp-ativo",
            "endereco",
            "127.0.0.1:1025"
        ),
        "SMTP em 127.0.0.1:1025"
    );
}
