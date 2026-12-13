//! Import des clients et des fournisseurs : coordonnées (création ou mise à jour par code) et
//! solde d'ouverture signé, écrit dans le grand livre (`opening`) d'un tiers sans écriture.

use std::collections::{BTreeMap, HashMap};

use rust_decimal::Decimal;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    dto::import::{ImportSummary, RowError},
    errors::{AppError, AppResult},
    repositories::{
        customer_repo::{self, NewCustomer},
        import_repo, purchase_repo,
    },
};

use super::{
    ImportCtx,
    sheet::{self, Column, Row, Sheet},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartyKind {
    Customer,
    Supplier,
}

const CODE: Column = Column {
    key: "code",
    label: "Code",
    required: true,
    help: "Code du tiers (50 caractères au plus) : son auxiliaire comptable. Code existant : tiers mis à jour. « COMPTOIR » est réservé.",
};
const NAME: Column = Column {
    key: "name",
    label: "Nom",
    required: true,
    help: "Nom ou raison sociale.",
};
const PHONE: Column = Column {
    key: "phone",
    label: "Téléphone",
    required: false,
    help: "Vide : inchangé.",
};
const ADDRESS: Column = Column {
    key: "address",
    label: "Adresse",
    required: false,
    help: "Vide : inchangée.",
};
const CREDIT_LIMIT: Column = Column {
    key: "credit_limit",
    label: "Plafond de crédit",
    required: false,
    help: "Encours maximal autorisé (0 = pas de crédit). Vide : inchangé (0 à la création).",
};
const BALANCE: Column = Column {
    key: "balance",
    label: "Solde dû",
    required: false,
    help: "Solde d'ouverture, signé (négatif = avoir ou avance). Vide ou 0 : aucune reprise. Accepté seulement pour un tiers sans aucune écriture.",
};

pub const CUSTOMER_COLUMNS: &[Column] = &[CODE, NAME, PHONE, ADDRESS, CREDIT_LIMIT, BALANCE];
pub const SUPPLIER_COLUMNS: &[Column] = &[CODE, NAME, PHONE, ADDRESS, BALANCE];
pub const CUSTOMER_EXAMPLE: &[&str] = &[
    "C001",
    "Maquis Le Palmier",
    "0700000000",
    "Abidjan",
    "50000",
    "15000",
];
pub fn example(kind: PartyKind) -> &'static [&'static str] {
    match kind {
        PartyKind::Customer => CUSTOMER_EXAMPLE,
        PartyKind::Supplier => SUPPLIER_EXAMPLE,
    }
}

pub const SUPPLIER_EXAMPLE: &[&str] =
    &["F001", "Brasserie du Sud", "0700000000", "Abidjan", "30000"];

const CODE_MAX: usize = 50;
const NAME_MAX: usize = 200;
const PHONE_MAX: usize = 30;
const ADDRESS_MAX: usize = 500;
const NOTE: &str = "Reprise des soldes d'ouverture";

struct Line {
    line: u32,
    code: String,
    name: String,
    phone: Option<String>,
    address: Option<String>,
    credit_limit: Option<Decimal>,
    balance: Decimal,
}

pub fn columns(kind: PartyKind) -> &'static [Column] {
    match kind {
        PartyKind::Customer => CUSTOMER_COLUMNS,
        PartyKind::Supplier => SUPPLIER_COLUMNS,
    }
}

fn read_line(kind: PartyKind, row: &Row) -> Result<Line, Vec<RowError>> {
    let mut errors = Vec::new();
    let mut err = |c: &Column, code: &str, msg: String| {
        errors.push(RowError::new(row.line, Some(c.label), code, msg));
    };
    let mut text = |c: &Column, max: usize| -> Option<String> {
        match row.get(c.key) {
            None if c.required => {
                err(c, "REQUIRED", "valeur obligatoire".into());
                None
            }
            None => None,
            Some(v) if v.chars().count() > max => {
                err(c, "TOO_LONG", format!("{max} caractères au plus"));
                None
            }
            Some(v) => Some(v.to_owned()),
        }
    };
    let code = text(&CODE, CODE_MAX);
    let name = text(&NAME, NAME_MAX);
    let phone = text(&PHONE, PHONE_MAX);
    let address = text(&ADDRESS, ADDRESS_MAX);
    let mut parse = |c: &Column, f: fn(&str) -> Result<Decimal, String>| -> Option<Decimal> {
        let v = row.get(c.key)?;
        f(v).map_err(|m| {
            errors.push(RowError::new(row.line, Some(c.label), "INVALID_VALUE", m));
        })
        .ok()
    };
    let credit_limit = match kind {
        PartyKind::Customer => parse(&CREDIT_LIMIT, sheet::money),
        PartyKind::Supplier => None,
    };
    let balance = parse(&BALANCE, sheet::signed_money).unwrap_or(Decimal::ZERO);
    if let Some(c) = &code
        && c.eq_ignore_ascii_case("COMPTOIR")
    {
        errors.push(RowError::new(
            row.line,
            Some(CODE.label),
            "RESERVED_CODE",
            "« COMPTOIR » est réservé aux ventes anonymes",
        ));
    }
    match (code, name) {
        (Some(code), Some(name)) if errors.is_empty() => Ok(Line {
            line: row.line,
            code,
            name,
            phone,
            address,
            credit_limit,
            balance,
        }),
        _ => Err(errors),
    }
}

async fn find_id(conn: &mut PgConnection, kind: PartyKind, code: &str) -> AppResult<Option<Uuid>> {
    Ok(match kind {
        PartyKind::Customer => import_repo::customer_id_by_code(conn, code).await?,
        PartyKind::Supplier => import_repo::supplier_id_by_code(conn, code).await?,
    })
}

pub async fn process(
    conn: &mut PgConnection,
    ctx: &ImportCtx,
    sheet: &Sheet,
    kind: PartyKind,
) -> AppResult<(Vec<RowError>, ImportSummary)> {
    let depot_id = ctx.depot()?;
    let mut errors = Vec::new();
    let mut lines: Vec<Line> = Vec::new();
    let mut seen: HashMap<String, u32> = HashMap::new();
    for row in &sheet.rows {
        match read_line(kind, row) {
            Ok(l) => {
                if let Some(prev) = seen.insert(l.code.to_lowercase(), l.line) {
                    errors.push(RowError::new(
                        l.line,
                        Some(CODE.label),
                        "DUPLICATE_CODE",
                        format!("code déjà présent ligne {prev}"),
                    ));
                } else {
                    lines.push(l);
                }
            }
            Err(e) => errors.extend(e),
        }
    }

    // Tiers existants verrouillés par id croissant (ordre des verrous), avant tout contrôle.
    let mut existing: BTreeMap<Uuid, usize> = BTreeMap::new();
    let mut ids: Vec<Option<Uuid>> = Vec::with_capacity(lines.len());
    for (i, l) in lines.iter().enumerate() {
        let id = find_id(conn, kind, &l.code).await?;
        if let Some(id) = id {
            existing.insert(id, i);
        }
        ids.push(id);
    }
    let mut summary = ImportSummary::default();
    let mut total = Decimal::ZERO;
    for (&id, &i) in &existing {
        lock(conn, kind, id).await?;
        let l = &lines[i];
        if !l.balance.is_zero() && has_entries(conn, kind, id).await? {
            errors.push(RowError::new(
                l.line,
                Some(BALANCE.label),
                "OPENING_ALREADY_SET",
                "solde d'ouverture déjà repris ou tiers déjà actif (écritures au grand livre)",
            ));
        }
    }
    for (l, id) in lines.iter().zip(&ids) {
        if id.is_some() {
            summary.updated += 1;
        } else {
            summary.created += 1;
        }
        total += l.balance;
    }
    match kind {
        PartyKind::Customer => summary.customer_balance = Some(total),
        PartyKind::Supplier => summary.supplier_balance = Some(total),
    }
    if !errors.is_empty() {
        errors.sort_by_key(|e| e.line);
        return Ok((errors, summary));
    }

    let reference = ctx.import_id.to_string();
    for (l, id) in lines.iter().zip(ids) {
        let id = save(conn, kind, l, id).await?;
        if !l.balance.is_zero() {
            post_opening(conn, kind, ctx, depot_id, id, l.balance, &reference).await?;
        }
    }
    Ok((errors, summary))
}

async fn lock(conn: &mut PgConnection, kind: PartyKind, id: Uuid) -> AppResult<()> {
    let found = match kind {
        PartyKind::Customer => customer_repo::lock(conn, id).await?.is_some(),
        PartyKind::Supplier => purchase_repo::lock_supplier(conn, id).await?.is_some(),
    };
    if found {
        Ok(())
    } else {
        Err(AppError::Internal("tiers disparu pendant l'import".into()))
    }
}

async fn has_entries(conn: &mut PgConnection, kind: PartyKind, id: Uuid) -> AppResult<bool> {
    Ok(match kind {
        PartyKind::Customer => import_repo::customer_has_entries(conn, id).await?,
        PartyKind::Supplier => import_repo::supplier_has_entries(conn, id).await?,
    })
}

/// Crée ou met à jour le tiers ; le code existant est conservé (aucun changement d'auxiliaire).
async fn save(
    conn: &mut PgConnection,
    kind: PartyKind,
    l: &Line,
    id: Option<Uuid>,
) -> AppResult<Uuid> {
    match (kind, id) {
        (PartyKind::Customer, None) => Ok(customer_repo::insert(
            conn,
            NewCustomer {
                code: &l.code,
                name: &l.name,
                phone: l.phone.as_deref(),
                address: l.address.as_deref(),
                credit_limit: l.credit_limit.unwrap_or(Decimal::ZERO),
            },
        )
        .await?
        .id),
        (PartyKind::Customer, Some(id)) => {
            let mut c = customer_repo::find(conn, id)
                .await?
                .ok_or_else(|| AppError::Internal("client disparu pendant l'import".into()))?;
            c.name.clone_from(&l.name);
            if l.phone.is_some() {
                c.phone.clone_from(&l.phone);
            }
            if l.address.is_some() {
                c.address.clone_from(&l.address);
            }
            if let Some(v) = l.credit_limit {
                c.credit_limit = v;
            }
            customer_repo::update(conn, &c).await?;
            Ok(id)
        }
        (PartyKind::Supplier, None) => Ok(purchase_repo::insert_supplier(
            conn,
            &l.code,
            &l.name,
            l.phone.as_deref(),
            l.address.as_deref(),
        )
        .await?
        .id),
        (PartyKind::Supplier, Some(id)) => {
            let mut s = purchase_repo::find_supplier(conn, id)
                .await?
                .ok_or_else(|| AppError::Internal("fournisseur disparu pendant l'import".into()))?;
            s.name.clone_from(&l.name);
            if l.phone.is_some() {
                s.phone.clone_from(&l.phone);
            }
            if l.address.is_some() {
                s.address.clone_from(&l.address);
            }
            purchase_repo::update_supplier(conn, &s).await?;
            Ok(id)
        }
    }
}

async fn post_opening(
    conn: &mut PgConnection,
    kind: PartyKind,
    ctx: &ImportCtx,
    depot_id: Uuid,
    id: Uuid,
    amount: Decimal,
    reference: &str,
) -> AppResult<()> {
    match kind {
        PartyKind::Customer => {
            customer_repo::post_entry(
                conn,
                customer_repo::NewEntry {
                    customer_id: id,
                    depot_id,
                    entry_type: "opening",
                    amount,
                    payment_method: None,
                    reference_type: Some("import"),
                    reference_id: Some(reference),
                    user_id: ctx.user_id,
                    note: Some(NOTE),
                },
            )
            .await?
        }
        PartyKind::Supplier => {
            purchase_repo::post_entry(
                conn,
                purchase_repo::NewEntry {
                    supplier_id: id,
                    depot_id,
                    entry_type: "opening",
                    amount,
                    payment_method: None,
                    reference_type: Some("import"),
                    reference_id: Some(reference),
                    user_id: ctx.user_id,
                    note: Some(NOTE),
                },
            )
            .await?
        }
    }
    Ok(())
}
