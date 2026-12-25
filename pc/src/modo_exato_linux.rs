//! No Linux o tamanho do monitor virtual é decidido pelo portal do desktop;
//! não existe a etapa de cadastrar a resolução exata no Registro.

use crate::idioma::t;

pub const ARGUMENTO: &str = "--ativar-resolucao";

#[allow(dead_code)]
pub fn pedir(_: (u32, u32)) -> Result<(), String> {
    Err(t("No Linux a resolução é escolhida pelo gerenciador de telas do desktop.", "On Linux the resolution is chosen by the desktop's display manager.", "En Linux la resolución la elige el gestor de pantallas del escritorio.").into())
}

pub fn aplicar(_: u32, _: u32) -> bool {
    false
}
