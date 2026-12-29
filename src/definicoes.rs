//! Definições guardadas em JSON na pasta de configuração do utilizador.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};
use strum::{IntoStaticStr, VariantArray};

pub const PORTA_PREDEFINIDA: u16 = 1025;
pub const LIMITES_DE_MENSAGENS: [usize; 4] = [100, 500, 1000, 5000];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Idioma {
    #[default]
    #[serde(rename = "pt-PT")]
    Portugues,
    #[serde(rename = "en")]
    Ingles,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tema {
    #[default]
    Sistema,
    Claro,
    Escuro,
}

/// Cores de destaque: as do Tailwind, com os mesmos nomes. Cada uma tem um bloco em `tailwind.css`.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, IntoStaticStr, VariantArray,
)]
#[serde(rename_all = "lowercase")]
#[strum(serialize_all = "lowercase")]
pub enum Cor {
    /// Usa o tom base.
    #[default]
    Nenhuma,
    Red,
    Orange,
    Amber,
    Yellow,
    Lime,
    Green,
    Emerald,
    Teal,
    Cyan,
    Sky,
    Blue,
    Indigo,
    Violet,
    Purple,
    Fuchsia,
    Pink,
    Rose,
}

/// Cinzentos do Tailwind, para o fundo, as linhas e o texto.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, IntoStaticStr, VariantArray,
)]
#[serde(rename_all = "lowercase")]
#[strum(serialize_all = "lowercase")]
pub enum Tom {
    #[default]
    Neutral,
    Slate,
    Gray,
    Zinc,
    Stone,
    Mauve,
    Olive,
    Mist,
    Taupe,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Definicoes {
    pub porta: u16,
    pub idioma: Idioma,
    pub tema: Tema,
    pub cor: Cor,
    pub tom: Tom,
    /// Fechar a janela deixa a aplicação na bandeja do sistema, a receber.
    pub bandeja: bool,
    /// Avisa quando chega um e-mail e a janela não está à frente.
    pub notificacoes: bool,
    /// Carrega imagens e estilos da rede sem perguntar.
    pub conteudo_remoto: bool,
    /// Acima deste número saem as mensagens mais antigas.
    pub maximo_de_mensagens: usize,
    pub sidebar_recolhida: bool,
}

impl Default for Definicoes {
    fn default() -> Self {
        Self {
            porta: PORTA_PREDEFINIDA,
            idioma: Idioma::default(),
            tema: Tema::default(),
            cor: Cor::default(),
            tom: Tom::default(),
            bandeja: true,
            notificacoes: true,
            conteudo_remoto: false,
            maximo_de_mensagens: 500,
            sidebar_recolhida: false,
        }
    }
}

impl Definicoes {
    /// Em Windows: `%APPDATA%\inboxide\definicoes.json`.
    pub fn caminho() -> Option<PathBuf> {
        Some(dirs::config_dir()?.join("inboxide").join("definicoes.json"))
    }

    /// Lê as definições do utilizador. Aproveita as da pasta `local-mailserver`,
    /// o nome anterior da aplicação, enquanto não existirem outras.
    pub fn abrir() -> Self {
        let Some(caminho) = Self::caminho() else {
            return Self::default();
        };
        let anterior = dirs::config_dir().map(|p| p.join("local-mailserver/definicoes.json"));
        Self::ler_ou_anterior(&caminho, anterior.as_deref())
    }

    fn ler_ou_anterior(caminho: &Path, anterior: Option<&Path>) -> Self {
        match anterior {
            Some(anterior) if !caminho.exists() => Self::ler(anterior),
            _ => Self::ler(caminho),
        }
    }

    /// Um ficheiro em falta ou inválido dá as predefinições: a aplicação abre sempre.
    pub fn ler(caminho: &Path) -> Self {
        let mut lidas: Self = fs::read(caminho)
            .ok()
            .and_then(|dados| serde_json::from_slice(&dados).ok())
            .unwrap_or_default();
        if lidas.porta == 0 {
            lidas.porta = PORTA_PREDEFINIDA;
        }
        lidas.maximo_de_mensagens = lidas.maximo_de_mensagens.clamp(1, 5000);
        lidas
    }

    /// Escreve primeiro ao lado, para uma falha a meio não estragar o ficheiro atual.
    pub fn guardar(&self, caminho: &Path) -> io::Result<()> {
        if let Some(pasta) = caminho.parent() {
            fs::create_dir_all(pasta)?;
        }
        let temporario = caminho.with_extension("json.tmp");
        fs::write(&temporario, serde_json::to_vec_pretty(self)?)?;
        fs::rename(temporario, caminho)
    }
}

/// Aceita só números de 1 a 65535.
pub fn validar_porta(valor: &str) -> Option<u16> {
    valor.trim().parse().ok().filter(|porta| *porta != 0)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn guarda_e_volta_a_ler() {
        let pasta = std::env::temp_dir().join(format!("inboxide-{}", std::process::id()));
        let caminho = pasta.join("sub").join("definicoes.json");
        assert_eq!(Definicoes::ler(&caminho), Definicoes::default());

        let novas = Definicoes {
            porta: 2525,
            idioma: Idioma::Ingles,
            tema: Tema::Escuro,
            cor: Cor::Emerald,
            tom: Tom::Slate,
            notificacoes: false,
            ..Default::default()
        };
        novas.guardar(&caminho).unwrap();
        // A segunda gravação substitui um ficheiro que já existe.
        novas.guardar(&caminho).unwrap();
        assert_eq!(Definicoes::ler(&caminho), novas);

        fs::write(&caminho, r#"{"porta": 0, "tema": "escuro"}"#).unwrap();
        let parciais = Definicoes::ler(&caminho);
        assert_eq!(
            (parciais.porta, parciais.tema),
            (PORTA_PREDEFINIDA, Tema::Escuro)
        );
        fs::write(&caminho, "{estragado").unwrap();
        assert_eq!(Definicoes::ler(&caminho), Definicoes::default());
        fs::remove_dir_all(pasta).unwrap();
    }

    #[test]
    fn aproveita_as_definicoes_do_nome_anterior() {
        let pasta = std::env::temp_dir().join(format!("inboxide-nome-{}", std::process::id()));
        let (nova, anterior) = (pasta.join("nova.json"), pasta.join("anterior.json"));
        let com_porta = |porta| Definicoes {
            porta,
            ..Default::default()
        };
        com_porta(2525).guardar(&anterior).unwrap();
        assert_eq!(
            Definicoes::ler_ou_anterior(&nova, Some(&anterior)).porta,
            2525
        );
        com_porta(3030).guardar(&nova).unwrap();
        assert_eq!(
            Definicoes::ler_ou_anterior(&nova, Some(&anterior)).porta,
            3030
        );
        fs::remove_dir_all(pasta).unwrap();
    }

    #[test]
    fn cada_cor_e_cada_tom_tem_css() {
        let css = include_str!("../assets/tailwind.css");
        let cores = Cor::VARIANTS
            .iter()
            .skip(1)
            .map(|c| ("cor", <&str>::from(c)));
        let tons = Tom::VARIANTS.iter().map(|t| ("tom", <&str>::from(t)));
        for (tipo, nome) in cores.chain(tons) {
            assert!(css.contains(&format!("[data-{tipo}={nome}]")), "{nome}");
            assert!(css.contains(&format!("--color-{nome}-500:")), "{nome}");
        }
    }

    #[test]
    fn valida_portas() {
        assert_eq!(validar_porta(" 2525 "), Some(2525));
        for invalida in ["", "0", "65536", "-1", "abc"] {
            assert_eq!(validar_porta(invalida), None, "{invalida}");
        }
    }
}
