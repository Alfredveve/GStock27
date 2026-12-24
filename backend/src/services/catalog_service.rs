use rust_decimal::Decimal;
use serde_json::json;
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

use crate::{
    dto::{
        catalog::{
            CreateCategory, CreatePackaging, CreateProduct, ProductListParams, ProductResponse,
            UpdateCategory, UpdatePackaging, UpdateProduct,
        },
        common::{DEFAULT_LIMIT, ListParams, MAX_LIMIT, Page, money, required_text},
    },
    errors::{AppError, AppResult},
    middleware::auth::AuthUser,
    models::{
        catalog::{Category, Packaging, Product, ProductKind},
        user::Role,
    },
    repositories::{
        audit_repo::{self, AuditEntry},
        catalog_repo::{self as repo, NewPackaging, NewProduct, ProductFilter},
        settings_repo,
    },
    services::{margin, packaging_price},
    state::AppState,
};

/// Rôles autorisés à modifier le catalogue (prix inclus).
const CATALOG_WRITERS: &[Role] = &[Role::Admin, Role::Superuser];
const NAME_MAX: usize = 120;
const SKU_MAX: usize = 40;
const BARCODE_MAX: usize = 64;

fn audit<'a>(
    auth: &AuthUser,
    action: &'a str,
    entity_type: &'a str,
    id: Uuid,
    old: Option<serde_json::Value>,
    new: Option<serde_json::Value>,
) -> AuditEntry<'a> {
    AuditEntry {
        user_id: Some(auth.id()),
        depot_id: None,
        action,
        entity_type,
        entity_id: Some(id.to_string()),
        old_values: old,
        new_values: new,
        reason: None,
        ip_address: None,
    }
}

fn barcode(v: Option<&str>) -> AppResult<Option<String>> {
    match v.map(str::trim).filter(|s| !s.is_empty()) {
        None => Ok(None),
        Some(s) => required_text("barcode", s, BARCODE_MAX).map(Some),
    }
}

/// Échappe `\`, `%`, `_` pour un motif LIKE « contient ».
fn like_pattern(term: &str) -> String {
    let escaped = term
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");
    format!("%{escaped}%")
}

// ----------------------------- Catégories -----------------------------

pub async fn list_categories(state: &AppState, p: ListParams) -> AppResult<Page<Category>> {
    let items = repo::list_categories(&state.db, p.updated_since, p.limit(), p.offset()).await?;
    Ok(Page {
        items,
        limit: p.limit(),
        offset: p.offset(),
    })
}

pub async fn create_category(
    state: &AppState,
    auth: &AuthUser,
    req: CreateCategory,
) -> AppResult<Category> {
    auth.require_role(CATALOG_WRITERS)?;
    let name = required_text("name", &req.name, NAME_MAX)?;
    let mut tx = state.db.begin().await?;
    let c = repo::insert_category(&mut tx, &name).await?;
    audit_repo::insert(
        &mut tx,
        audit(
            auth,
            "category.create",
            "category",
            c.id,
            None,
            Some(json!(c)),
        ),
    )
    .await?;
    tx.commit().await?;
    Ok(c)
}

/// Suppression d'une catégorie jamais utilisée par un produit (sinon 409, comme les comptes).
pub async fn delete_category(state: &AppState, auth: &AuthUser, id: Uuid) -> AppResult<()> {
    auth.require_role(CATALOG_WRITERS)?;
    let mut tx = state.db.begin().await?;
    let old = repo::find_category_for_update(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::NotFound("catégorie introuvable".into()))?;
    let used = repo::count_products_in_category(&mut tx, id).await?;
    if used > 0 {
        return Err(AppError::Conflict(format!(
            "catégorie utilisée par {used} produit(s) : suppression impossible"
        )));
    }
    repo::delete_category(&mut tx, id).await?;
    audit_repo::insert(
        &mut tx,
        audit(
            auth,
            "category.delete",
            "category",
            id,
            Some(json!(old)),
            None,
        ),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

pub async fn update_category(
    state: &AppState,
    auth: &AuthUser,
    id: Uuid,
    req: UpdateCategory,
) -> AppResult<Category> {
    auth.require_role(CATALOG_WRITERS)?;
    let mut tx = state.db.begin().await?;
    let old = repo::find_category_for_update(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::NotFound("catégorie introuvable".into()))?;
    let name = match &req.name {
        Some(n) => required_text("name", n, NAME_MAX)?,
        None => old.name.clone(),
    };
    let saved =
        repo::update_category(&mut tx, id, &name, req.is_active.unwrap_or(old.is_active)).await?;
    audit_repo::insert(
        &mut tx,
        audit(
            auth,
            "category.update",
            "category",
            id,
            Some(json!(old)),
            Some(json!(saved)),
        ),
    )
    .await?;
    tx.commit().await?;
    Ok(saved)
}

// ----------------------------- Produits -----------------------------

async fn with_packagings(
    state: &AppState,
    products: Vec<Product>,
) -> AppResult<Vec<ProductResponse>> {
    let ids: Vec<Uuid> = products.iter().map(|p| p.id).collect();
    let mut by_product: HashMap<Uuid, Vec<Packaging>> = HashMap::new();
    for pk in repo::packagings_for(&state.db, &ids).await? {
        by_product.entry(pk.product_id).or_default().push(pk);
    }
    Ok(products
        .into_iter()
        .map(|p| {
            let packagings = by_product.remove(&p.id).unwrap_or_default();
            ProductResponse {
                product: p,
                packagings,
            }
        })
        .collect())
}

/// Catalogue lisible par tout utilisateur authentifié (POS).
pub async fn list_products(
    state: &AppState,
    p: ProductListParams,
) -> AppResult<Page<ProductResponse>> {
    let limit = p.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
    let offset = p.offset.unwrap_or(0).max(0);
    let term = p.search.as_deref().map(str::trim).filter(|s| !s.is_empty());
    let like = term.map(like_pattern);
    let products = repo::list_products(
        &state.db,
        ProductFilter {
            updated_since: p.updated_since,
            like: like.as_deref(),
            barcode: term,
            category_id: p.category_id,
            active: p.active,
            limit,
            offset,
        },
    )
    .await?;
    Ok(Page {
        items: with_packagings(state, products).await?,
        limit,
        offset,
    })
}

pub async fn get_product(state: &AppState, id: Uuid) -> AppResult<ProductResponse> {
    let mut conn = state.db.acquire().await?;
    let p = repo::find_product(&mut conn, id)
        .await?
        .ok_or_else(|| AppError::NotFound("produit introuvable".into()))?;
    drop(conn);
    with_packagings(state, vec![p])
        .await?
        .pop()
        .ok_or_else(|| AppError::Internal("produit perdu".into()))
}

/// Règle de prix : le prix Détail s'applique à l'unité de base, le prix Gros aux
/// conditionnements non-unité (carton, casier, pack). Appliquée aussi par la contrainte
/// SQL `packagings_price_by_unit` (migration 0028).
pub(crate) fn check_price_by_unit(
    is_base: bool,
    price_retail: Option<Decimal>,
    price_wholesale: Option<Decimal>,
) -> AppResult<()> {
    if is_base && price_wholesale.is_some() {
        return Err(AppError::BadRequest(
            "l'unité de base n'a qu'un prix détail (pas de prix gros)".into(),
        ));
    }
    if !is_base && price_retail.is_some() {
        return Err(AppError::BadRequest(
            "un conditionnement non-unité n'a qu'un prix gros (pas de prix détail)".into(),
        ));
    }
    Ok(())
}

/// Prix de référence de l'unité de base (détail et achat), pour les règles des deux niveaux.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct BaseRef {
    pub price_retail: Option<Decimal>,
    pub purchase_price: Option<Decimal>,
}

fn base_ref(rows: &[Packaging]) -> AppResult<BaseRef> {
    rows.iter()
        .find(|p| p.is_base)
        .map(|b| BaseRef {
            price_retail: b.price_retail,
            purchase_price: b.purchase_price,
        })
        .ok_or_else(|| AppError::Internal("unité de base absente".into()))
}

/// Un produit a au plus deux conditionnements actifs : le détail (base) et un gros.
/// Refuse d'ajouter ou d'activer un second gros.
fn ensure_gros_slot_free(rows: &[Packaging], except: Option<Uuid>) -> AppResult<()> {
    let taken = rows
        .iter()
        .any(|p| !p.is_base && p.is_active && Some(p.id) != except);
    if taken {
        return Err(AppError::BadRequest(
            "un produit n'a qu'un conditionnement gros actif : désactiver l'autre d'abord".into(),
        ));
    }
    Ok(())
}

/// Gros non saisi = référence de l'unité × unités, puis contrôle gros ≥ unité (vente et achat).
fn gros_prices(
    base: BaseRef,
    units: i32,
    sale: Option<Decimal>,
    purchase: Option<Decimal>,
) -> AppResult<(Option<Decimal>, Option<Decimal>)> {
    let sale = packaging_price::default_wholesale(base.price_retail, sale, units)?;
    let purchase = packaging_price::default_wholesale(base.purchase_price, purchase, units)?;
    if let (Some(w), Some(u)) = (sale, base.price_retail) {
        packaging_price::check_not_below_unit("prix de vente", w, u, units)?;
    }
    if let (Some(w), Some(u)) = (purchase, base.purchase_price) {
        packaging_price::check_not_below_unit("prix d'achat", w, u, units)?;
    }
    Ok((sale, purchase))
}

fn new_packaging<'a>(
    product_id: Uuid,
    name: &'a str,
    barcode: Option<&'a str>,
    req: &CreatePackaging,
    base: BaseRef,
) -> AppResult<NewPackaging<'a>> {
    if req.units_per_package < 2 {
        return Err(AppError::BadRequest(
            "units_per_package doit être ≥ 2 (l'unité de base a déjà le facteur 1)".into(),
        ));
    }
    let price_retail = money::validate_opt("price_retail", req.price_retail)?;
    let price_wholesale = money::validate_opt("price_wholesale", req.price_wholesale)?;
    let purchase = money::validate_opt("purchase_price", req.purchase_price)?;
    check_price_by_unit(false, price_retail, price_wholesale)?;
    let (price_wholesale, purchase_price) =
        gros_prices(base, req.units_per_package, price_wholesale, purchase)?;
    Ok(NewPackaging {
        product_id,
        name,
        units_per_package: req.units_per_package,
        is_base: false,
        barcode,
        price_retail,
        price_wholesale,
        purchase_price,
        is_sellable: req.is_sellable.unwrap_or(true),
        is_purchasable: req.is_purchasable.unwrap_or(true),
    })
}

pub async fn create_product(
    state: &AppState,
    auth: &AuthUser,
    req: CreateProduct,
) -> AppResult<ProductResponse> {
    auth.require_role(CATALOG_WRITERS)?;
    let sku = required_text("sku", &req.sku, SKU_MAX)?;
    let name = required_text("name", &req.name, NAME_MAX)?;
    let kind = req.kind.unwrap_or(ProductKind::Product);
    let track_stock = match kind {
        ProductKind::Service if req.track_stock == Some(true) => {
            return Err(AppError::BadRequest(
                "un service ne peut pas être stocké".into(),
            ));
        }
        ProductKind::Service => false,
        ProductKind::Product => req.track_stock.unwrap_or(true),
    };

    let base_name = required_text("base_unit.name", &req.base_unit.name, NAME_MAX)?;
    let base_barcode = barcode(req.base_unit.barcode.as_deref())?;
    let base_retail = money::validate_opt("base_unit.price_retail", req.base_unit.price_retail)?;
    let base_wholesale =
        money::validate_opt("base_unit.price_wholesale", req.base_unit.price_wholesale)?;
    let base_purchase =
        money::validate_opt("base_unit.purchase_price", req.base_unit.purchase_price)?;
    check_price_by_unit(true, base_retail, base_wholesale)?;
    let base = BaseRef {
        price_retail: base_retail,
        purchase_price: base_purchase,
    };

    // Normalise et contrôle les doublons de noms avant d'écrire (message clair plutôt qu'un 409 SQL).
    let mut seen = HashSet::from([base_name.to_lowercase()]);
    let mut extra = Vec::with_capacity(req.packagings.len());
    for pk in &req.packagings {
        let n = required_text("packagings.name", &pk.name, NAME_MAX)?;
        if !seen.insert(n.to_lowercase()) {
            return Err(AppError::BadRequest(format!(
                "conditionnement en double : {n}"
            )));
        }
        extra.push((n, barcode(pk.barcode.as_deref())?, pk));
    }

    let mut tx = state.db.begin().await?;
    let product = repo::insert_product(
        &mut tx,
        NewProduct {
            sku: &sku,
            name: &name,
            category_id: req.category_id,
            kind: kind.as_str(),
            is_alcoholic: req.is_alcoholic.unwrap_or(false),
            track_stock,
        },
    )
    .await?;
    let mut packagings = vec![
        repo::insert_packaging(
            &mut tx,
            NewPackaging {
                product_id: product.id,
                name: &base_name,
                units_per_package: 1,
                is_base: true,
                barcode: base_barcode.as_deref(),
                price_retail: base_retail,
                price_wholesale: base_wholesale,
                purchase_price: base_purchase,
                is_sellable: true,
                is_purchasable: true,
            },
        )
        .await?,
    ];
    for (n, bc, pk) in &extra {
        let np = new_packaging(product.id, n, bc.as_deref(), pk, base)?;
        packagings.push(repo::insert_packaging(&mut tx, np).await?);
    }
    packagings.sort_by_key(|p| p.units_per_package);

    let resp = ProductResponse {
        product,
        packagings,
    };
    audit_repo::insert(
        &mut tx,
        audit(
            auth,
            "product.create",
            "product",
            resp.product.id,
            None,
            Some(json!(resp)),
        ),
    )
    .await?;
    tx.commit().await?;
    Ok(resp)
}

pub async fn update_product(
    state: &AppState,
    auth: &AuthUser,
    id: Uuid,
    req: UpdateProduct,
) -> AppResult<ProductResponse> {
    auth.require_role(CATALOG_WRITERS)?;
    if req.margin_threshold.is_some() {
        auth.require_role(&[Role::Admin])?;
    }
    let mut tx = state.db.begin().await?;
    let old = repo::find_product_for_update(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::NotFound("produit introuvable".into()))?;

    let mut new = old.clone();
    if let Some(v) = req.margin_threshold {
        if v.is_some_and(|t| !margin::is_valid_threshold(t)) {
            return Err(AppError::BadRequest(
                "seuil de marge : de 0 à 100 %, 4 décimales maximum".into(),
            ));
        }
        new.margin_threshold = v.map(|t| t.normalize());
    }
    if let Some(v) = &req.sku {
        new.sku = required_text("sku", v, SKU_MAX)?;
    }
    if let Some(v) = &req.name {
        new.name = required_text("name", v, NAME_MAX)?;
    }
    if let Some(c) = req.category_id {
        new.category_id = c;
    }
    if let Some(v) = req.is_alcoholic {
        new.is_alcoholic = v;
    }
    if let Some(v) = req.track_stock {
        if v && old.kind == ProductKind::Service.as_str() {
            return Err(AppError::BadRequest(
                "un service ne peut pas être stocké".into(),
            ));
        }
        new.track_stock = v;
    }
    if let Some(v) = req.is_active {
        new.is_active = v;
    }

    let saved = repo::update_product(&mut tx, &new).await?;
    audit_repo::insert(
        &mut tx,
        audit(
            auth,
            "product.update",
            "product",
            id,
            Some(json!(old)),
            Some(json!(saved)),
        ),
    )
    .await?;
    tx.commit().await?;
    get_product(state, id).await
}

pub async fn add_packaging(
    state: &AppState,
    auth: &AuthUser,
    product_id: Uuid,
    req: CreatePackaging,
) -> AppResult<Packaging> {
    auth.require_role(CATALOG_WRITERS)?;
    let name = required_text("name", &req.name, NAME_MAX)?;
    let bc = barcode(req.barcode.as_deref())?;

    let mut tx = state.db.begin().await?;
    repo::find_product_for_update(&mut tx, product_id)
        .await?
        .ok_or_else(|| AppError::NotFound("produit introuvable".into()))?;
    let existing = repo::packagings_of_product_for_update(&mut tx, product_id).await?;
    ensure_gros_slot_free(&existing, None)?;
    let np = new_packaging(product_id, &name, bc.as_deref(), &req, base_ref(&existing)?)?;
    let pk = repo::insert_packaging(&mut tx, np).await?;
    repo::touch_product(&mut tx, product_id).await?;
    audit_repo::insert(
        &mut tx,
        audit(
            auth,
            "packaging.create",
            "packaging",
            pk.id,
            None,
            Some(json!(pk)),
        ),
    )
    .await?;
    tx.commit().await?;
    Ok(pk)
}

pub async fn update_packaging(
    state: &AppState,
    auth: &AuthUser,
    product_id: Uuid,
    id: Uuid,
    req: UpdatePackaging,
) -> AppResult<Packaging> {
    auth.require_role(CATALOG_WRITERS)?;
    let mut tx = state.db.begin().await?;
    // Tous les conditionnements du produit, verrouillés dans un ordre fixe (évite les interblocages).
    let all = repo::packagings_of_product_for_update(&mut tx, product_id).await?;
    let old = all
        .iter()
        .find(|p| p.id == id)
        .cloned()
        .ok_or_else(|| AppError::NotFound("conditionnement introuvable".into()))?;

    let mut new = old.clone();
    if let Some(v) = &req.name {
        new.name = required_text("name", v, NAME_MAX)?;
    }
    if let Some(v) = &req.barcode {
        new.barcode = barcode(v.as_deref())?;
    }
    if let Some(v) = req.price_retail {
        new.price_retail = money::validate_opt("price_retail", v)?;
    }
    if let Some(v) = req.price_wholesale {
        new.price_wholesale = money::validate_opt("price_wholesale", v)?;
    }
    if let Some(v) = req.purchase_price {
        new.purchase_price = money::validate_opt("purchase_price", v)?;
    }
    if let Some(v) = req.is_sellable {
        new.is_sellable = v;
    }
    if let Some(v) = req.is_purchasable {
        new.is_purchasable = v;
    }
    if let Some(v) = req.is_active {
        if !v && old.is_base {
            return Err(AppError::BadRequest(
                "l'unité de base ne peut pas être désactivée (désactiver le produit)".into(),
            ));
        }
        if v && !old.is_base && !old.is_active {
            ensure_gros_slot_free(&all, Some(id))?;
        }
        new.is_active = v;
    }

    check_price_by_unit(new.is_base, new.price_retail, new.price_wholesale)?;
    // Règle gros ≥ unité : vérifiée contre l'unité enregistrée (gros modifié) ou contre le
    // nouveau prix de l'unité (unité modifiée, tous les gros du produit).
    if new.is_base {
        let base = BaseRef {
            price_retail: new.price_retail,
            purchase_price: new.purchase_price,
        };
        for g in all.iter().filter(|p| !p.is_base) {
            if let (Some(w), Some(u)) = (g.price_wholesale, base.price_retail) {
                packaging_price::check_not_below_unit("prix de vente", w, u, g.units_per_package)?;
            }
            if let (Some(w), Some(u)) = (g.purchase_price, base.purchase_price) {
                packaging_price::check_not_below_unit("prix d'achat", w, u, g.units_per_package)?;
            }
        }
    } else {
        let base = base_ref(&all)?;
        if let (Some(w), Some(u)) = (new.price_wholesale, base.price_retail) {
            packaging_price::check_not_below_unit("prix de vente", w, u, new.units_per_package)?;
        }
        if let (Some(w), Some(u)) = (new.purchase_price, base.purchase_price) {
            packaging_price::check_not_below_unit("prix d'achat", w, u, new.units_per_package)?;
        }
    }

    // Prix sous le seuil de marge : Admin + motif (audité). CUMP agrégé sur tous les dépôts.
    let price_moved =
        old.price_retail != new.price_retail || old.price_wholesale != new.price_wholesale;
    let margin_reason = req
        .margin_reason
        .as_deref()
        .map(str::trim)
        .filter(|r| !r.is_empty())
        .map(str::to_owned);
    if price_moved {
        let product = repo::find_product(&mut tx, product_id)
            .await?
            .ok_or_else(|| AppError::NotFound("produit introuvable".into()))?;
        let (qty, value) = repo::stock_totals(&mut tx, product_id).await?;
        let global = settings_repo::margin(&mut tx).await?;
        let threshold = margin::effective_threshold(product.margin_threshold, global);
        let units = i64::from(new.units_per_package);
        let below = [new.price_retail, new.price_wholesale]
            .into_iter()
            .flatten()
            .any(|price| margin::packaging_below_threshold(price, units, qty, value, threshold));
        if below {
            auth.require_role(&[Role::Admin])?;
            if margin_reason.is_none() {
                return Err(AppError::MarginBelowThreshold(format!(
                    "prix sous le seuil de marge ({threshold} %) : motif requis"
                )));
            }
        }
    }

    let saved = repo::update_packaging(&mut tx, &new).await?;
    repo::touch_product(&mut tx, product_id).await?;
    let price_changed =
        old.price_retail != saved.price_retail || old.price_wholesale != saved.price_wholesale;
    let mut entry = audit(
        auth,
        if price_changed {
            "packaging.price_change"
        } else {
            "packaging.update"
        },
        "packaging",
        id,
        Some(json!(old)),
        Some(json!(saved)),
    );
    entry.reason = margin_reason.as_deref();
    audit_repo::insert(&mut tx, entry).await?;
    tx.commit().await?;
    Ok(saved)
}

#[cfg(test)]
mod tests {
    use super::like_pattern;

    #[test]
    fn like_pattern_escapes_wildcards() {
        assert_eq!(like_pattern("50%_a\\b"), "%50\\%\\_a\\\\b%");
    }
}
