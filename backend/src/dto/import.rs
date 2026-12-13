use serde::Serialize;
use utoipa::ToSchema;

/// Erreur d'une ligne du fichier importé (`line` = numéro de ligne du fichier, 1 = en-têtes ;
/// 0 = erreur portant sur le fichier entier).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct RowError {
    pub line: u32,
    /// Libellé de la colonne concernée, si l'erreur porte sur une cellule.
    pub column: Option<String>,
    pub code: String,
    pub message: String,
}

impl RowError {
    pub fn new(line: u32, column: Option<&str>, code: &str, message: impl Into<String>) -> Self {
        Self {
            line,
            column: column.map(str::to_owned),
            code: code.to_owned(),
            message: message.into(),
        }
    }
}
