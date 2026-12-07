//! Planification pure (sans base) du déconditionnement automatique.
//!
//! Pour retirer `need` conditionnements cibles (facteur `f`) quand le stock de la cible est
//! insuffisant, on ouvre des conditionnements de facteur supérieur `F`, du plus petit au plus
//! grand. Ouvrir un `F` donne `F / f` cibles et `F % f` unités de base (reste).
//! Les conditionnements plus petits ne sont jamais « reconditionnés » : si l'ouverture des
//! supérieurs ne suffit pas, le retrait est refusé.
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bal {
    pub packaging_id: Uuid,
    pub factor: i64,
    pub is_base: bool,
    pub quantity: i64,
}

/// Ouverture de `count` conditionnements `from` → `into_target` cibles + `into_base` unités de base.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unpack {
    pub from: Uuid,
    pub from_factor: i64,
    pub count: i64,
    pub into_target: i64,
    pub into_base: i64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum PlanError {
    UnknownPackaging,
    /// Quantités en unité de base : demandé / mobilisable (cible + supérieurs).
    Insufficient {
        requested_base: i64,
        available_base: i64,
    },
    Overflow,
}

/// Renvoie les ouvertures nécessaires (vide si la cible suffit).
pub fn plan(balances: &[Bal], target: Uuid, need: i64) -> Result<Vec<Unpack>, PlanError> {
    let t = balances
        .iter()
        .find(|b| b.packaging_id == target)
        .ok_or(PlanError::UnknownPackaging)?;
    let f = t.factor;
    let mut have = t.quantity;
    if have >= need {
        return Ok(Vec::new());
    }

    let mut larger: Vec<&Bal> = balances
        .iter()
        .filter(|b| b.factor > f && b.quantity > 0)
        .collect();
    larger.sort_by_key(|b| (b.factor, b.packaging_id));

    let mut ops = Vec::new();
    for b in larger {
        if have >= need {
            break;
        }
        let gained = b.factor / f; // ≥ 1 car F > f
        let rem = b.factor % f;
        let deficit = need - have;
        // Division entière arrondie au supérieur (valeurs > 0 ; `div_ceil` signé est instable).
        let count = (deficit / gained + i64::from(deficit % gained != 0)).min(b.quantity);
        let into_target = count.checked_mul(gained).ok_or(PlanError::Overflow)?;
        have = have.checked_add(into_target).ok_or(PlanError::Overflow)?;
        ops.push(Unpack {
            from: b.packaging_id,
            from_factor: b.factor,
            count,
            into_target,
            into_base: count.checked_mul(rem).ok_or(PlanError::Overflow)?,
        });
    }

    if have < need {
        let mobilisable = balances
            .iter()
            .filter(|b| b.factor >= f)
            .try_fold(0i64, |acc, b| {
                b.quantity
                    .checked_mul(b.factor)
                    .and_then(|v| acc.checked_add(v))
            })
            .ok_or(PlanError::Overflow)?;
        return Err(PlanError::Insufficient {
            requested_base: need.checked_mul(f).ok_or(PlanError::Overflow)?,
            available_base: mobilisable,
        });
    }
    Ok(ops)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(n: u128) -> Uuid {
        Uuid::from_u128(n)
    }
    fn bal(n: u128, factor: i64, quantity: i64) -> Bal {
        Bal {
            packaging_id: id(n),
            factor,
            is_base: factor == 1,
            quantity,
        }
    }

    // bouteille (1), pack (6), carton (12), casier (24)
    fn stock(b: i64, p: i64, c: i64, k: i64) -> Vec<Bal> {
        vec![bal(1, 1, b), bal(6, 6, p), bal(12, 12, c), bal(24, 24, k)]
    }

    #[test]
    fn enough_target_no_unpack() {
        assert_eq!(plan(&stock(10, 0, 0, 1), id(1), 10), Ok(vec![]));
    }

    #[test]
    fn opens_smallest_larger_first() {
        // 5 bouteilles, 1 pack, 2 casiers : vendre 8 → ouvrir le pack (6) suffit.
        let ops = plan(&stock(5, 1, 0, 2), id(1), 8);
        assert_eq!(
            ops,
            Ok(vec![Unpack {
                from: id(6),
                from_factor: 6,
                count: 1,
                into_target: 6,
                into_base: 0
            }])
        );
    }

    #[test]
    fn opens_several_and_cascades_to_bigger() {
        // 0 bouteille, 1 pack, 0 carton, 3 casiers : vendre 40 → pack (6) + 2 casiers (48).
        let ops = plan(&stock(0, 1, 0, 3), id(1), 40);
        assert_eq!(
            ops,
            Ok(vec![
                Unpack {
                    from: id(6),
                    from_factor: 6,
                    count: 1,
                    into_target: 6,
                    into_base: 0
                },
                Unpack {
                    from: id(24),
                    from_factor: 24,
                    count: 2,
                    into_target: 48,
                    into_base: 0
                },
            ])
        );
    }

    #[test]
    fn non_base_target_with_remainder() {
        // Cible carton (12), source « caisse 30 » : 30 = 2 cartons + 6 unités de base.
        let bals = vec![bal(1, 1, 0), bal(12, 12, 0), bal(30, 30, 1)];
        assert_eq!(
            plan(&bals, id(12), 2),
            Ok(vec![Unpack {
                from: id(30),
                from_factor: 30,
                count: 1,
                into_target: 2,
                into_base: 6
            }])
        );
    }

    #[test]
    fn never_repacks_smaller_units() {
        // 30 bouteilles libres mais aucun casier : vendre 1 casier est refusé.
        assert_eq!(
            plan(&stock(30, 0, 0, 0), id(24), 1),
            Err(PlanError::Insufficient {
                requested_base: 24,
                available_base: 0
            })
        );
    }

    #[test]
    fn insufficient_global_stock() {
        assert_eq!(
            plan(&stock(5, 1, 0, 0), id(1), 12),
            Err(PlanError::Insufficient {
                requested_base: 12,
                available_base: 11
            })
        );
    }

    #[test]
    fn unknown_target() {
        assert_eq!(
            plan(&stock(1, 0, 0, 0), id(99), 1),
            Err(PlanError::UnknownPackaging)
        );
    }
}
