//! Synchronisation différentielle (`GET /sync/pull`) : pages de modifications depuis un curseur.
//!
//! Curseur opaque (JSON en hexadécimal) :
//! - `hw` : position haute par entité, **sans** chevauchement (ce qui a déjà été remis) ;
//! - `run` : positions de pagination en cours, présent seulement tant que le cycle n'est pas fini.
//!
//! Début de cycle (`run` absent) : chaque entité repart de `hw.t − 60 s`. Les lignes relues sont
//! sans effet côté client (il n'applique une ligne que si elle est plus récente que la sienne).
//! Ce recul couvre les transactions qui committent après leur écriture (ligne « perdue » sinon).
use std::collections::HashMap;

use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    dto::{
        sync::{SnapshotBalance, SnapshotQty},
        sync_pull::{
            ContainerChange, CustomerChange, HoldingChange, PackagingChange, ProductChange,
            StockChange, SyncChanges, SyncPullPage,
        },
    },
    errors::{AppError, AppResult},
    repositories::sync_pull_repo as repo,
};

pub const DEFAULT_LIMIT: i64 = 500;
pub const MAX_LIMIT: i64 = 2000;
const OVERLAP_SECS: i64 = 60;

/// Position `(updated_at, clé, clé secondaire)` ; `k2` vaut `nil` sauf pour les détenus.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
struct Pos {
    t: DateTime<Utc>,
    k: Uuid,
    k2: Uuid,
}

impl Pos {
    fn origin() -> Self {
        Self::at(DateTime::<Utc>::UNIX_EPOCH, Uuid::nil(), Uuid::nil())
    }

    fn at(t: DateTime<Utc>, k: Uuid, k2: Uuid) -> Self {
        Self { t, k, k2 }
    }

    /// Début de cycle : fenêtre de chevauchement, sans clé.
    fn overlapped(self) -> Self {
        Self::at(
            self.t - Duration::seconds(OVERLAP_SECS),
            Uuid::nil(),
            Uuid::nil(),
        )
    }

    fn bump(&mut self, candidate: Self) {
        if candidate > *self {
            *self = candidate;
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
struct Positions {
    products: Pos,
    packagings: Pos,
    containers: Pos,
    stock: Pos,
    customers: Pos,
    holdings: Pos,
}

impl Positions {
    fn origin() -> Self {
        let o = Pos::origin();
        Self {
            products: o,
            packagings: o,
            containers: o,
            stock: o,
            customers: o,
            holdings: o,
        }
    }

    fn overlapped(self) -> Self {
        Self {
            products: self.products.overlapped(),
            packagings: self.packagings.overlapped(),
            containers: self.containers.overlapped(),
            stock: self.stock.overlapped(),
            customers: self.customers.overlapped(),
            holdings: self.holdings.overlapped(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
struct Cursor {
    hw: Positions,
    run: Option<Positions>,
}

impl Cursor {
    fn initial() -> Self {
        Self {
            hw: Positions::origin(),
            run: None,
        }
    }

    /// Positions de départ de la page demandée.
    fn start(&self) -> Positions {
        self.run.unwrap_or_else(|| self.hw.overlapped())
    }
}

fn encode(cursor: &Cursor) -> AppResult<String> {
    let bytes = serde_json::to_vec(cursor)
        .map_err(|e| AppError::Internal(format!("curseur de synchro : {e}")))?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

fn decode(raw: &str) -> AppResult<Cursor> {
    let invalid = || AppError::BadRequest("curseur de synchronisation invalide".into());
    if !raw.len().is_multiple_of(2) || !raw.is_ascii() {
        return Err(invalid());
    }
    let bytes = (0..raw.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&raw[i..i + 2], 16).map_err(|_| invalid()))
        .collect::<AppResult<Vec<u8>>>()?;
    serde_json::from_slice(&bytes).map_err(|_| invalid())
}

fn is_full(rows: usize, limit: i64) -> bool {
    i64::try_from(rows).map(|n| n >= limit).unwrap_or(true)
}

/// Une page de modifications pour le dépôt, à partir du curseur (ou depuis l'origine).
pub async fn pull(
    db: &PgPool,
    depot_id: Uuid,
    cursor: Option<&str>,
    limit: i64,
) -> AppResult<SyncPullPage> {
    if !(1..=MAX_LIMIT).contains(&limit) {
        return Err(AppError::BadRequest(format!(
            "limit doit être compris entre 1 et {MAX_LIMIT}"
        )));
    }
    let cur = match cursor {
        Some(raw) => decode(raw)?,
        None => Cursor::initial(),
    };
    let start = cur.start();
    let mut next = start;
    let mut hw = cur.hw;
    let mut full = false;
    let mut changes = SyncChanges::default();

    // Produits (pierres tombales comprises).
    let p = start.products;
    let rows = repo::products_after(db, p.t, p.k, limit).await?;
    full |= is_full(rows.len(), limit);
    if let Some(r) = rows.last() {
        next.products = Pos::at(r.updated_at, r.id, Uuid::nil());
        hw.products.bump(next.products);
    }
    changes.products = rows
        .into_iter()
        .map(|r| ProductChange {
            id: r.id,
            sku: r.sku,
            name: r.name,
            track_stock: r.track_stock,
            is_active: r.is_active,
            updated_at: r.updated_at,
        })
        .collect();

    // Emballages avec leur composition. La composition n'a pas d'horodatage propre : chaque
    // changement date l'emballage parent (`container_repo::clear_composition`).
    let p = start.packagings;
    let rows = repo::packagings_after(db, p.t, p.k, limit).await?;
    full |= is_full(rows.len(), limit);
    if let Some(r) = rows.last() {
        next.packagings = Pos::at(r.updated_at, r.id, Uuid::nil());
        hw.packagings.bump(next.packagings);
    }
    let ids: Vec<Uuid> = rows.iter().map(|r| r.id).collect();
    let mut compositions: HashMap<Uuid, Vec<SnapshotQty>> = HashMap::new();
    for c in repo::compositions_for(db, &ids).await? {
        compositions
            .entry(c.packaging_id)
            .or_default()
            .push(SnapshotQty {
                container_id: c.container_id,
                quantity: c.quantity,
            });
    }
    changes.packagings = rows
        .into_iter()
        .map(|r| PackagingChange {
            containers: compositions.remove(&r.id).unwrap_or_default(),
            id: r.id,
            product_id: r.product_id,
            name: r.name,
            units_per_package: r.units_per_package,
            is_base: r.is_base,
            is_sellable: r.is_sellable,
            price_retail: r.price_retail.map(|d| d.normalize()),
            price_wholesale: r.price_wholesale.map(|d| d.normalize()),
            is_active: r.is_active,
            updated_at: r.updated_at,
        })
        .collect();

    // Consignes.
    let p = start.containers;
    let rows = repo::containers_after(db, p.t, p.k, limit).await?;
    full |= is_full(rows.len(), limit);
    if let Some(r) = rows.last() {
        next.containers = Pos::at(r.updated_at, r.id, Uuid::nil());
        hw.containers.bump(next.containers);
    }
    changes.containers = rows
        .into_iter()
        .map(|r| ContainerChange {
            id: r.id,
            name: r.name,
            deposit_price: r.deposit_price.normalize(),
            is_active: r.is_active,
            updated_at: r.updated_at,
        })
        .collect();

    // Stock du dépôt : une entrée par produit, soldes par conditionnement.
    let p = start.stock;
    let rows = repo::stock_after(db, depot_id, p.t, p.k, limit).await?;
    full |= is_full(rows.len(), limit);
    if let Some(r) = rows.last() {
        next.stock = Pos::at(r.updated_at, r.product_id, Uuid::nil());
        hw.stock.bump(next.stock);
    }
    let product_ids: Vec<Uuid> = rows.iter().map(|r| r.product_id).collect();
    let mut balances: HashMap<Uuid, Vec<SnapshotBalance>> = HashMap::new();
    for b in repo::balances_for(db, depot_id, &product_ids).await? {
        balances
            .entry(b.product_id)
            .or_default()
            .push(SnapshotBalance {
                packaging_id: b.packaging_id,
                quantity: b.quantity,
            });
    }
    changes.stock = rows
        .into_iter()
        .map(|r| StockChange {
            balances: balances.remove(&r.product_id).unwrap_or_default(),
            product_id: r.product_id,
            quantity_base: r.quantity_base,
            updated_at: r.updated_at,
        })
        .collect();

    // Clients (pierres tombales comprises).
    let p = start.customers;
    let rows = repo::customers_after(db, p.t, p.k, limit).await?;
    full |= is_full(rows.len(), limit);
    if let Some(r) = rows.last() {
        next.customers = Pos::at(r.updated_at, r.id, Uuid::nil());
        hw.customers.bump(next.customers);
    }
    changes.customers = rows
        .into_iter()
        .map(|r| CustomerChange {
            id: r.id,
            code: r.code,
            name: r.name,
            phone: r.phone,
            is_active: r.is_active,
            updated_at: r.updated_at,
        })
        .collect();

    // Emballages détenus par les clients (ligne par couple client/emballage).
    let p = start.holdings;
    let rows = repo::holdings_after(db, p.t, p.k, p.k2, limit).await?;
    full |= is_full(rows.len(), limit);
    if let Some(r) = rows.last() {
        next.holdings = Pos::at(r.updated_at, r.customer_id, r.container_id);
        hw.holdings.bump(next.holdings);
    }
    changes.customer_holdings = rows
        .into_iter()
        .map(|r| HoldingChange {
            customer_id: r.customer_id,
            container_id: r.container_id,
            quantity: r.quantity,
            updated_at: r.updated_at,
        })
        .collect();

    let cursor = Cursor {
        hw,
        run: full.then_some(next),
    };
    Ok(SyncPullPage {
        generated_at: Utc::now(),
        has_more: full,
        cursor: encode(&cursor)?,
        changes,
    })
}
