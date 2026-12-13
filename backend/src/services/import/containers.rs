//! Import des emballages en circulation : vides au dépôt, détenus par les clients, dus aux
//! fournisseurs (quantités seulement, mouvements `opening`), pour des couples sans mouvement.

use std::collections::{BTreeMap, HashMap};

use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    dto::import::{ImportSummary, RowError},
    errors::AppResult,
    models::container::ContainerMovementType,
    repositories::import_repo,
    services::container_service::{self, ApplyCtx, ContainerDelta, Party},
};

use super::{
    ImportCtx,
    sheet::{self, Column, Row, Sheet},
};

const HOLDER: Column = Column {
    key: "holder",
    label: "Détenteur",
    required: true,
    help: "dépôt (vides du dépôt choisi), client ou fournisseur.",
};
const CODE: Column = Column {
    key: "code",
    label: "Code du tiers",
    required: false,
    help: "Code du client ou du fournisseur (obligatoire sauf pour le dépôt).",
};
const CONTAINER: Column = Column {
    key: "container",
    label: "Emballage",
    required: true,
    help: "Code ou nom d'un emballage existant.",
};
const QUANTITY: Column = Column {
    key: "quantity",
    label: "Quantité",
    required: true,
    help: "Nombre entier supérieur à 0 : vides au dépôt, détenus par le client ou dus au fournisseur.",
};

pub const COLUMNS: &[Column] = &[HOLDER, CODE, CONTAINER, QUANTITY];
pub const EXAMPLE: &[&str] = &["client", "C001", "CAS", "12"];
const REASON: &str = "Reprise des emballages";

/// Détenteur ordonné : dépôt, puis clients, puis fournisseurs (ordre des verrous).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Holder {
    Depot,
    Customer(Uuid),
    Supplier(Uuid),
}

impl Holder {
    fn party(self) -> Party {
        match self {
            Self::Depot => Party::None,
            Self::Customer(id) => Party::Customer(id),
            Self::Supplier(id) => Party::Supplier(id),
        }
    }
}

enum HolderKind {
    Depot,
    Customer,
    Supplier,
}

fn holder_kind(v: &str) -> Result<HolderKind, String> {
    match sheet::normalize_header(v).as_str() {
        "depot" => Ok(HolderKind::Depot),
        "client" => Ok(HolderKind::Customer),
        "fournisseur" => Ok(HolderKind::Supplier),
        _ => Err(format!("« {v} » : attendu dépôt, client ou fournisseur")),
    }
}

fn err(row: &Row, c: &Column, code: &str, msg: impl Into<String>) -> RowError {
    RowError::new(row.line, Some(c.label), code, msg)
}

/// Ligne résolue : (détenteur, emballage, quantité) ou erreurs.
async fn resolve(
    conn: &mut PgConnection,
    row: &Row,
) -> AppResult<Result<(Holder, Uuid, i64), Vec<RowError>>> {
    let mut errors = Vec::new();
    let kind = match row.get(HOLDER.key) {
        None => {
            errors.push(err(row, &HOLDER, "REQUIRED", "valeur obligatoire"));
            None
        }
        Some(v) => holder_kind(v)
            .map_err(|m| errors.push(err(row, &HOLDER, "INVALID_VALUE", m)))
            .ok(),
    };
    let quantity = match row.get(QUANTITY.key) {
        None => {
            errors.push(err(row, &QUANTITY, "REQUIRED", "valeur obligatoire"));
            None
        }
        Some(v) => sheet::positive_int(v)
            .map_err(|m| errors.push(err(row, &QUANTITY, "INVALID_VALUE", m)))
            .ok(),
    };
    let holder = match (kind, row.get(CODE.key)) {
        (None, _) => None,
        (Some(HolderKind::Depot), _) => Some(Holder::Depot),
        (Some(_), None) => {
            errors.push(err(row, &CODE, "REQUIRED", "code du tiers obligatoire"));
            None
        }
        (Some(HolderKind::Customer), Some(code)) => {
            match import_repo::customer_id_by_code(conn, code).await? {
                Some(id) => Some(Holder::Customer(id)),
                None => {
                    errors.push(err(
                        row,
                        &CODE,
                        "UNKNOWN_PARTY",
                        format!("client inconnu : {code}"),
                    ));
                    None
                }
            }
        }
        (Some(HolderKind::Supplier), Some(code)) => {
            match import_repo::supplier_id_by_code(conn, code).await? {
                Some(id) => Some(Holder::Supplier(id)),
                None => {
                    errors.push(err(
                        row,
                        &CODE,
                        "UNKNOWN_PARTY",
                        format!("fournisseur inconnu : {code}"),
                    ));
                    None
                }
            }
        }
    };
    let container = match row.get(CONTAINER.key) {
        None => {
            errors.push(err(row, &CONTAINER, "REQUIRED", "valeur obligatoire"));
            None
        }
        Some(key) => match import_repo::container_by_key(conn, key).await? {
            Some(id) => Some(id),
            None => {
                errors.push(err(
                    row,
                    &CONTAINER,
                    "UNKNOWN_CONTAINER",
                    format!("emballage inconnu : {key}"),
                ));
                None
            }
        },
    };
    Ok(match (holder, container, quantity) {
        (Some(h), Some(c), Some(q)) if errors.is_empty() => Ok((h, c, q)),
        _ => Err(errors),
    })
}

async fn has_movements(
    conn: &mut PgConnection,
    depot_id: Uuid,
    holder: Holder,
    container: Uuid,
) -> AppResult<bool> {
    Ok(match holder {
        Holder::Depot => {
            import_repo::depot_container_has_movements(conn, depot_id, container).await?
        }
        Holder::Customer(id) => {
            import_repo::customer_container_has_movements(conn, id, container).await?
        }
        Holder::Supplier(id) => {
            import_repo::supplier_container_has_movements(conn, id, container).await?
        }
    })
}

pub async fn process(
    conn: &mut PgConnection,
    ctx: &ImportCtx,
    sheet: &Sheet,
) -> AppResult<(Vec<RowError>, ImportSummary)> {
    let depot_id = ctx.depot()?;
    let mut errors = Vec::new();
    let mut seen: HashMap<(Holder, Uuid), u32> = HashMap::new();
    let mut by_holder: BTreeMap<Holder, Vec<(Uuid, i64)>> = BTreeMap::new();
    let mut total: i64 = 0;
    for row in &sheet.rows {
        let (holder, container, quantity) = match resolve(conn, row).await? {
            Ok(x) => x,
            Err(e) => {
                errors.extend(e);
                continue;
            }
        };
        if let Some(prev) = seen.insert((holder, container), row.line) {
            errors.push(err(
                row,
                &CONTAINER,
                "DUPLICATE_LINE",
                format!("même détenteur et emballage que la ligne {prev}"),
            ));
            continue;
        }
        if has_movements(conn, depot_id, holder, container).await? {
            errors.push(err(
                row,
                &CONTAINER,
                "OPENING_ALREADY_SET",
                "emballages déjà repris ou déjà mouvementés pour ce détenteur",
            ));
            continue;
        }
        total = total.saturating_add(quantity);
        by_holder
            .entry(holder)
            .or_default()
            .push((container, quantity));
    }
    let summary = ImportSummary {
        created: u32::try_from(seen.len()).unwrap_or(u32::MAX),
        container_quantity: Some(total),
        ..ImportSummary::default()
    };
    if !errors.is_empty() {
        errors.sort_by_key(|e| e.line);
        return Ok((errors, summary));
    }

    let reference = ctx.import_id.to_string();
    for (holder, items) in by_holder {
        let deltas = items
            .into_iter()
            .map(|(container_id, q)| ContainerDelta {
                container_id,
                kind: ContainerMovementType::Opening,
                empty_delta: if holder == Holder::Depot { q } else { 0 },
                party_delta: if holder == Holder::Depot { 0 } else { q },
                spill_to_empties: false,
            })
            .collect();
        container_service::apply_deltas(
            conn,
            &ApplyCtx {
                operation_id: ctx.import_id,
                depot_id,
                party: holder.party(),
                reference_type: Some("import"),
                reference_id: Some(&reference),
                user_id: ctx.user_id,
                reason: Some(REASON),
            },
            deltas,
        )
        .await?;
    }
    Ok((errors, summary))
}
