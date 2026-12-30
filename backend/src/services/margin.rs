//! Seuil de marge minimale : fonctions pures, sans accès base.
//!
//! Aucune division : la comparaison se fait par multiplication, donc sans arrondi intermédiaire.
//! Marge = (prix − coût) / prix ; « sous le seuil » ⇔ (prix − coût) × 100 < seuil × prix.

use rust_decimal::Decimal;

const HUNDRED: Decimal = Decimal::ONE_HUNDRED;

/// Taux valide : 0 à 100 %, 4 décimales au plus.
pub fn is_valid_threshold(percent: Decimal) -> bool {
    percent >= Decimal::ZERO && percent <= HUNDRED && percent.normalize().scale() <= 4
}

/// Seuil applicable : la surcharge du produit si elle existe, sinon le seuil global.
pub fn effective_threshold(product: Option<Decimal>, global: Decimal) -> Decimal {
    product.unwrap_or(global)
}

/// Vente ou achat sous le seuil de marge. Un prix nul avec un coût positif est sous le seuil.
pub fn is_below_threshold(price: Decimal, unit_cost: Decimal, threshold_percent: Decimal) -> bool {
    (price - unit_cost) * HUNDRED < threshold_percent * price
}

/// Conditionnement sous le seuil, CUMP agrégé (`stock_value` / `quantity_base` sur tous les
/// dépôts). Coût du conditionnement = CUMP × `units` ; comparé par multiplication, sans division.
pub fn packaging_below_threshold(
    price: Decimal,
    units: i64,
    quantity_base: i64,
    stock_value: Decimal,
    threshold_percent: Decimal,
) -> bool {
    if quantity_base <= 0 {
        return false;
    }
    let list = price.checked_mul(Decimal::from(quantity_base));
    let cost = stock_value.checked_mul(Decimal::from(units));
    match (list, cost) {
        (Some(l), Some(c)) => is_below_threshold(l, c, threshold_percent),
        _ => false,
    }
}

/// Vente à perte : prix strictement inférieur au coût moyen pondéré.
pub fn is_loss(price: Decimal, unit_cost: Decimal) -> bool {
    price < unit_cost
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> Decimal {
        s.parse().expect("décimal de test valide")
    }

    #[test]
    fn product_threshold_overrides_global() {
        assert_eq!(effective_threshold(Some(d("8")), d("20")), d("8"));
        assert_eq!(effective_threshold(None, d("20")), d("20"));
        assert_eq!(effective_threshold(Some(d("0")), d("20")), d("0"));
    }

    #[test]
    fn threshold_bounds_and_scale() {
        assert!(is_valid_threshold(d("0")));
        assert!(is_valid_threshold(d("100")));
        assert!(is_valid_threshold(d("12.3456")));
        assert!(is_valid_threshold(d("10.50")));
        assert!(!is_valid_threshold(d("-0.01")));
        assert!(!is_valid_threshold(d("100.01")));
        assert!(!is_valid_threshold(d("12.34567")));
    }

    #[test]
    fn exactly_at_threshold_is_not_below() {
        // Marge exactement 20 % : pas d'alerte.
        assert!(!is_below_threshold(d("100"), d("80"), d("20")));
    }

    #[test]
    fn just_under_threshold_is_below() {
        // Marge 19,99 % : alerte.
        assert!(is_below_threshold(d("100"), d("80.01"), d("20")));
    }

    #[test]
    fn no_rounding_on_repeating_fractions() {
        // Marge exacte 33,33… % (1/3) : au-dessus du seuil 33,3333 %, donc pas d'alerte.
        assert!(!is_below_threshold(d("3"), d("2"), d("33.3333")));
        // Seuil 33,3334 % : au-dessus de la marge exacte, alerte.
        assert!(is_below_threshold(d("3"), d("2"), d("33.3334")));
    }

    #[test]
    fn loss_is_below_any_threshold() {
        assert!(is_loss(d("79"), d("80")));
        assert!(is_below_threshold(d("79"), d("80"), d("0")));
        assert!(!is_loss(d("80"), d("80")));
    }

    #[test]
    fn packaging_check_uses_cump_without_division() {
        // 2 bouteilles valorisées 1 000 : CUMP 500 ; prix 650 → marge 23,08 %.
        assert!(packaging_below_threshold(
            d("650"),
            1,
            2,
            d("1000"),
            d("30")
        ));
        assert!(!packaging_below_threshold(
            d("650"),
            1,
            2,
            d("1000"),
            d("20")
        ));
        // Casier de 24 : prix 20 000, 48 bouteilles valorisées 24 000 (CUMP 500 → casier 12 000).
        assert!(!packaging_below_threshold(
            d("20000"),
            24,
            48,
            d("24000"),
            d("20")
        ));
        assert!(packaging_below_threshold(
            d("20000"),
            24,
            72,
            d("50000"),
            d("20")
        ));
        // Stock vide : pas d'alerte.
        assert!(!packaging_below_threshold(d("650"), 1, 0, d("0"), d("30")));
    }

    #[test]
    fn zero_price_and_zero_cost_is_not_below() {
        assert!(!is_below_threshold(d("0"), d("0"), d("20")));
        assert!(is_below_threshold(d("0"), d("5"), d("0")));
    }
}
