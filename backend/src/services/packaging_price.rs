//! Règles des deux niveaux de conditionnement : détail = unité de base (facteur 1),
//! gros = un colis (carton, casier, pack). Fonctions pures, sans accès base.
//!
//! - Gros non saisi = référence de l'unité × unités par colis (achat et vente).
//! - Un prix gros (achat ou vente) ne peut pas être inférieur au prix d'une unité du même type.

use rust_decimal::Decimal;

use crate::errors::{AppError, AppResult};

/// Référence d'un colis : prix d'une unité × unités par colis.
pub fn reference(unit: Decimal, units: i32) -> AppResult<Decimal> {
    unit.checked_mul(Decimal::from(units))
        .ok_or_else(|| AppError::BadRequest("montant trop grand".into()))
}

/// Prix gros saisi, sinon valeur par défaut (prix unitaire × unités). `None` si ni l'un ni
/// l'autre n'existe.
pub fn default_wholesale(
    unit: Option<Decimal>,
    wholesale: Option<Decimal>,
    units: i32,
) -> AppResult<Option<Decimal>> {
    match (wholesale, unit) {
        (Some(w), _) => Ok(Some(w)),
        (None, Some(u)) => reference(u, units).map(Some),
        (None, None) => Ok(None),
    }
}

/// Refuse un prix gros inférieur au prix d'une unité du même type. Le message donne la
/// référence « prix unitaire × unités ».
pub fn check_not_below_unit(
    label: &str,
    wholesale: Decimal,
    unit: Decimal,
    units: i32,
) -> AppResult<()> {
    if wholesale < unit {
        let r = reference(unit, units)?;
        return Err(AppError::BadRequest(format!(
            "{label} gros ({wholesale}) inférieur au prix d'une unité ({unit}) : \
             référence {unit} × {units} = {r}"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    fn d(s: &str) -> Decimal {
        Decimal::from_str(s).expect("décimal de test valide")
    }

    #[test]
    fn default_wholesale_sale_is_retail_times_units() {
        // Bouteille à 650, casier de 24 non saisi : 650 × 24 = 15 600.
        assert_eq!(
            default_wholesale(Some(d("650")), None, 24).ok().flatten(),
            Some(d("15600"))
        );
    }

    #[test]
    fn default_wholesale_purchase_is_unit_cost_times_units() {
        // Achat unitaire 400, carton de 12 non saisi : 4 800.
        assert_eq!(
            default_wholesale(Some(d("400")), None, 12).ok().flatten(),
            Some(d("4800"))
        );
    }

    #[test]
    fn explicit_wholesale_is_kept_over_default() {
        assert_eq!(
            default_wholesale(Some(d("650")), Some(d("14000")), 24)
                .ok()
                .flatten(),
            Some(d("14000"))
        );
    }

    #[test]
    fn no_unit_price_means_no_default() {
        assert_eq!(default_wholesale(None, None, 24).ok().flatten(), None);
    }

    #[test]
    fn wholesale_below_unit_price_is_refused_with_reference() {
        let err = check_not_below_unit("prix de vente", d("600"), d("650"), 24)
            .expect_err("un gros sous le prix unitaire doit être refusé");
        let msg = match err {
            AppError::BadRequest(m) => m,
            other => panic!("erreur inattendue : {other:?}"),
        };
        assert!(msg.contains("650 × 24 = 15600"), "{msg}");
    }

    #[test]
    fn wholesale_equal_or_above_unit_price_is_accepted() {
        assert!(check_not_below_unit("prix de vente", d("650"), d("650"), 24).is_ok());
        assert!(check_not_below_unit("prix d'achat", d("15000"), d("650"), 24).is_ok());
    }
}
