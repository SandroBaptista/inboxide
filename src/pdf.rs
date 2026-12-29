//! Desenha páginas de PDF em PNG, sem depender do leitor de PDF do WebView.

use std::sync::Arc;

use hayro::{
    PixmapSettings, RenderCache, RenderSettings,
    hayro_interpret::InterpreterSettings,
    hayro_syntax::{LoadPdfError, Pdf},
    render,
    vello_cpu::color::palette::css::WHITE,
};

use crate::limites::{LADO_MAXIMO_PAGINA_PDF, LARGURA_PAGINA_PDF};

#[derive(Debug, Clone, PartialEq)]
pub struct Pagina {
    pub png: Vec<u8>,
    pub total: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroPdf {
    Protegido,
    Invalido,
}

/// `indice` começa em zero.
pub fn desenhar(dados: Arc<Vec<u8>>, indice: usize) -> Result<Pagina, ErroPdf> {
    let pdf = Pdf::new(dados).map_err(|erro| match erro {
        LoadPdfError::Decryption(_) => ErroPdf::Protegido,
        LoadPdfError::Invalid => ErroPdf::Invalido,
    })?;
    let paginas = pdf.pages();
    let pagina = paginas.get(indice).ok_or(ErroPdf::Invalido)?;
    let (largura, altura) = pagina.render_dimensions();
    let escala = (LARGURA_PAGINA_PDF / largura).min(LADO_MAXIMO_PAGINA_PDF / altura);
    // Numa página muito fina, o lado menor não pode chegar a zero píxeis.
    let ajustar = |lado: f32| escala.max(1.0 / lado);
    let imagem = render(
        pagina,
        &RenderCache::new(),
        &InterpreterSettings::default(),
        &RenderSettings::default(),
        &PixmapSettings {
            x_scale: ajustar(largura),
            y_scale: ajustar(altura),
            bg_color: WHITE,
        },
    );
    Ok(Pagina {
        png: imagem.into_png().map_err(|_| ErroPdf::Invalido)?,
        total: paginas.len(),
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    const EXEMPLO: &[u8] = include_bytes!("../examples/anexos/fatura.pdf");

    #[test]
    fn desenha_cada_pagina() {
        let dados = Arc::new(EXEMPLO.to_vec());
        let primeira = desenhar(dados.clone(), 0).unwrap();
        let segunda = desenhar(dados.clone(), 1).unwrap();
        assert_eq!(primeira.total, 2);
        assert!(primeira.png.starts_with(b"\x89PNG"));
        assert_ne!(primeira.png, segunda.png);
        assert_eq!(desenhar(dados, 2), Err(ErroPdf::Invalido));
    }

    #[test]
    fn recusa_o_que_nao_e_pdf() {
        for dados in [&b""[..], b"ola", b"%PDF-1.7\n"] {
            assert!(desenhar(Arc::new(dados.to_vec()), 0).is_err());
        }
    }
}
