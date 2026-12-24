//! Import du catalogue : une ligne par conditionnement, regroupées par SKU. Réimportable :
//! produit/conditionnement existant mis à jour ; facteur de conditionnement immuable.

use std::collections::{BTreeMap, HashMap, HashSet};

use rust_decimal::Decimal;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    dto::import::{ImportSummary, RowError},
    errors::AppResult,
    models::catalog::{Packaging, Product, ProductKind},
    repositories::{
        catalog_repo::{self, NewPackaging, NewProduct},
        container_repo, import_repo,
    },
};

use super::{
    ImportCtx,
    sheet::{self, Column, Row, Sheet},
};

pub const COLUMNS: &[Column] = &[
    Column {
        key: "sku",
        label: "SKU",
        required: true,
        help: "Référence unique du produit (40 caractères au plus). Une ligne par conditionnement : répéter le SKU.",
    },
    Column {
        key: "name",
        label: "Nom du produit",
        required: true,
        help: "Identique sur toutes les lignes d'un même SKU.",
    },
    Column {
        key: "category",
        label: "Catégorie",
        required: false,
        help: "Créée si elle n'existe pas.",
    },
    Column {
        key: "kind",
        label: "Type",
        required: false,
        help: "produit (défaut) ou service. Un service n'a qu'une unité de base, sans emballage.",
    },
    Column {
        key: "alcoholic",
        label: "Alcoolisé",
        required: false,
        help: "oui ou non (défaut non).",
    },
    Column {
        key: "packaging",
        label: "Conditionnement",
        required: true,
        help: "Nom du conditionnement (bouteille, casier, pack…).",
    },
    Column {
        key: "units",
        label: "Unités par conditionnement",
        required: true,
        help: "1 pour l'unité de base (une et une seule par produit), sinon le nombre d'unités de base contenues. Non modifiable ensuite.",
    },
    Column {
        key: "barcode",
        label: "Code-barres",
        required: false,
        help: "Unique. Vide : inchangé.",
    },
    Column {
        key: "price_retail",
        label: "Prix détail",
        required: false,
        help: "Unité de base (facteur 1) uniquement. Montant ≥ 0, 4 décimales au plus (« 1 234,50 » ou 1234.5). Vide : inchangé.",
    },
    Column {
        key: "price_wholesale",
        label: "Prix gros",
        required: false,
        help: "Conditionnements non-unité (carton, casier, pack) uniquement. Même format que le prix détail.",
    },
    Column {
        key: "sellable",
        label: "Vendable",
        required: false,
        help: "oui (défaut) ou non.",
    },
    Column {
        key: "purchasable",
        label: "Achetable",
        required: false,
        help: "oui (défaut) ou non.",
    },
    Column {
        key: "containers",
        label: "Emballages",
        required: false,
        help: "Composition consignée, emballages existants par code ou nom : Casier:1;Bouteille:24. Vide : inchangée.",
    },
];

pub const EXAMPLE: &[&str] = &[
    "BIERE-65",
    "Bière blonde 65 cl",
    "Bières",
    "produit",
    "oui",
    "bouteille",
    "1",
    "",
    "650",
    "",
    "oui",
    "oui",
    "",
];

const SKU_MAX: usize = 40;
const NAME_MAX: usize = 120;
const BARCODE_MAX: usize = 64;
const MAX_COMPOSITION_QTY: i64 = 10_000;

/// Ligne lue et convertie.
struct Line {
    line: u32,
    sku: String,
    name: String,
    category: Option<String>,
    kind: Option<ProductKind>,
    alcoholic: Option<bool>,
    packaging: String,
    units: i32,
    barcode: Option<String>,
    retail: Option<Decimal>,
    wholesale: Option<Decimal>,
    sellable: Option<bool>,
    purchasable: Option<bool>,
    containers: Option<Vec<(String, i32)>>,
}

fn label(key: &str) -> &'static str {
    COLUMNS
        .iter()
        .find(|c| c.key == key)
        .map_or("", |c| c.label)
}

struct Cells<'a> {
    row: &'a Row,
    errors: Vec<RowError>,
}

impl<'a> Cells<'a> {
    fn err(&mut self, key: &str, code: &str, msg: impl Into<String>) {
        self.errors
            .push(RowError::new(self.row.line, Some(label(key)), code, msg));
    }

    fn text(&mut self, key: &str, max: usize, required: bool) -> Option<String> {
        match self.row.get(key) {
            None => {
                if required {
                    self.err(key, "REQUIRED", "valeur obligatoire");
                }
                None
            }
            Some(v) if v.chars().count() > max => {
                self.err(key, "TOO_LONG", format!("{max} caractères au plus"));
                None
            }
            Some(v) => Some(v.to_owned()),
        }
    }

    fn parse<T>(&mut self, key: &str, f: fn(&str) -> Result<T, String>) -> Option<T> {
        let v = self.row.get(key)?;
        match f(v) {
            Ok(x) => Some(x),
            Err(m) => {
                self.err(key, "INVALID_VALUE", m);
                None
            }
        }
    }
}

fn product_kind(v: &str) -> Result<ProductKind, String> {
    match sheet::normalize_header(v).as_str() {
        "produit" | "product" => Ok(ProductKind::Product),
        "service" => Ok(ProductKind::Service),
        _ => Err(format!("« {v} » : attendu produit ou service")),
    }
}

fn composition(v: &str) -> Result<Vec<(String, i32)>, String> {
    let mut out = Vec::new();
    for part in v.split(';').map(str::trim).filter(|p| !p.is_empty()) {
        let (name, qty) = part
            .rsplit_once(':')
            .ok_or_else(|| format!("« {part} » : attendu Nom:quantité"))?;
        let qty = sheet::positive_int(qty)?;
        if qty > MAX_COMPOSITION_QTY {
            return Err(format!("quantité {MAX_COMPOSITION_QTY} au plus"));
        }
        let name = name.trim();
        if name.is_empty() {
            return Err(format!("« {part} » : nom d'emballage manquant"));
        }
        if out
            .iter()
            .any(|(n, _): &(String, i32)| n.to_lowercase() == name.to_lowercase())
        {
            return Err(format!("emballage en double : {name}"));
        }
        out.push((
            name.to_owned(),
            i32::try_from(qty).map_err(|e| e.to_string())?,
        ));
    }
    Ok(out)
}

fn read_line(row: &Row) -> Result<Line, Vec<RowError>> {
    let mut c = Cells {
        row,
        errors: Vec::new(),
    };
    let sku = c.text("sku", SKU_MAX, true);
    let name = c.text("name", NAME_MAX, true);
    let category = c.text("category", NAME_MAX, false);
    let kind = c.parse("kind", product_kind);
    let alcoholic = c.parse("alcoholic", sheet::boolean);
    let packaging = c.text("packaging", NAME_MAX, true);
    let units = match row.get("units") {
        None => {
            c.err("units", "REQUIRED", "valeur obligatoire");
            None
        }
        Some(_) => c
            .parse("units", sheet::positive_int)
            .and_then(|n| i32::try_from(n).ok()),
    };
    let barcode = c.text("barcode", BARCODE_MAX, false);
    let retail = c.parse("price_retail", sheet::money);
    let wholesale = c.parse("price_wholesale", sheet::money);
    let sellable = c.parse("sellable", sheet::boolean);
    let purchasable = c.parse("purchasable", sheet::boolean);
    let containers = c.parse("containers", composition);
    // Règle de prix : détail sur l'unité de base (units = 1), gros sur les autres conditionnements.
    if let Some(u) = units {
        if u == 1 && wholesale.is_some() {
            c.err(
                "price_wholesale",
                "PRICE_BY_UNIT",
                "l'unité de base n'a qu'un prix détail (pas de prix gros)",
            );
        }
        if u != 1 && retail.is_some() {
            c.err(
                "price_retail",
                "PRICE_BY_UNIT",
                "un conditionnement non-unité n'a qu'un prix gros (pas de prix détail)",
            );
        }
    }
    match (sku, name, packaging, units) {
        (Some(sku), Some(name), Some(packaging), Some(units)) if c.errors.is_empty() => Ok(Line {
            line: row.line,
            sku,
            name,
            category,
            kind,
            alcoholic,
            packaging,
            units,
            barcode,
            retail,
            wholesale,
            sellable,
            purchasable,
            containers,
        }),
        _ => Err(c.errors),
    }
}

/// Produit du fichier : ses lignes, rapprochement avec l'existant.
struct Group {
    lines: Vec<Line>,
    existing: Option<(Product, Vec<Packaging>)>,
}

/// Champs produit identiques sur toutes les lignes d'un SKU.
fn product_signature(l: &Line) -> (String, Option<String>, Option<ProductKind>, Option<bool>) {
    (
        l.name.clone(),
        l.category.as_deref().map(str::to_lowercase),
        l.kind,
        l.alcoholic,
    )
}

pub async fn process(
    conn: &mut PgConnection,
    _ctx: &ImportCtx,
    sheet: &Sheet,
) -> AppResult<(Vec<RowError>, ImportSummary)> {
    let mut errors = Vec::new();
    // SKU en minuscules → lignes ; ordre trié = ordre des verrous produits.
    let mut groups: BTreeMap<String, Group> = BTreeMap::new();
    for row in &sheet.rows {
        match read_line(row) {
            Ok(l) => groups
                .entry(l.sku.to_lowercase())
                .or_insert_with(|| Group {
                    lines: Vec::new(),
                    existing: None,
                })
                .lines
                .push(l),
            Err(e) => errors.extend(e),
        }
    }

    let mut barcodes: HashMap<String, u32> = HashMap::new();
    let mut containers: HashMap<String, Uuid> = HashMap::new();
    for (sku, g) in groups.iter_mut() {
        check_group(conn, sku, g, &mut barcodes, &mut containers, &mut errors).await?;
    }

    let mut summary = ImportSummary::default();
    for g in groups.values() {
        if g.existing.is_some() {
            summary.updated += 1;
        } else {
            summary.created += 1;
        }
    }
    if !errors.is_empty() {
        errors.sort_by_key(|e| e.line);
        return Ok((errors, summary));
    }

    let mut categories: HashMap<String, Uuid> = HashMap::new();
    for g in groups.values() {
        write_group(conn, g, &mut categories, &containers).await?;
    }
    Ok((errors, summary))
}

async fn check_group(
    conn: &mut PgConnection,
    sku: &str,
    g: &mut Group,
    barcodes: &mut HashMap<String, u32>,
    containers: &mut HashMap<String, Uuid>,
    errors: &mut Vec<RowError>,
) -> AppResult<()> {
    let first = &g.lines[0];
    let sig = product_signature(first);
    let kind = first.kind;
    let mut names = HashSet::new();
    for l in &g.lines {
        if product_signature(l) != sig {
            errors.push(RowError::new(
                l.line,
                None,
                "INCONSISTENT_PRODUCT",
                format!(
                    "nom, catégorie, type ou alcoolisé différent de la ligne {} pour le SKU {}",
                    first.line, l.sku
                ),
            ));
        }
        if !names.insert(l.packaging.to_lowercase()) {
            errors.push(RowError::new(
                l.line,
                Some(label("packaging")),
                "DUPLICATE_LINE",
                format!("conditionnement « {} » en double pour ce SKU", l.packaging),
            ));
        }
    }

    let existing = import_repo::product_by_sku_for_update(conn, sku).await?;
    let packagings = match &existing {
        Some(p) => import_repo::packagings_for_update(conn, p.id).await?,
        None => Vec::new(),
    };
    let effective_kind = match (&existing, kind) {
        (Some(p), Some(k)) if p.kind != k.as_str() => {
            errors.push(RowError::new(
                first.line,
                Some(label("kind")),
                "KIND_IMMUTABLE",
                format!("le type d'un produit existant ne change pas ({})", p.kind),
            ));
            k
        }
        (Some(p), _) if p.kind == ProductKind::Service.as_str() => ProductKind::Service,
        (Some(_), _) => ProductKind::Product,
        (None, k) => k.unwrap_or(ProductKind::Product),
    };

    let by_name: HashMap<String, &Packaging> = packagings
        .iter()
        .map(|p| (p.name.to_lowercase(), p))
        .collect();
    for l in &g.lines {
        if effective_kind == ProductKind::Service
            && (l.units != 1 || l.containers.as_ref().is_some_and(|c| !c.is_empty()))
        {
            errors.push(RowError::new(
                l.line,
                Some(label("units")),
                "SERVICE_PACKAGING",
                "un service n'a qu'une unité de base, sans emballage",
            ));
        }
        let current = by_name.get(&l.packaging.to_lowercase());
        match current {
            Some(pk) if i64::from(pk.units_per_package) != i64::from(l.units) => {
                errors.push(RowError::new(
                    l.line,
                    Some(label("units")),
                    "UNITS_IMMUTABLE",
                    format!(
                        "« {} » contient déjà {} unités : facteur non modifiable",
                        pk.name, pk.units_per_package
                    ),
                ));
            }
            None if existing.is_some() && l.units == 1 => {
                errors.push(RowError::new(
                    l.line,
                    Some(label("units")),
                    "BASE_REQUIRED",
                    "ce produit a déjà son unité de base (une seule par produit)",
                ));
            }
            _ => {}
        }
        if let Some(bc) = &l.barcode {
            if let Some(prev) = barcodes.insert(bc.clone(), l.line) {
                errors.push(RowError::new(
                    l.line,
                    Some(label("barcode")),
                    "DUPLICATE_BARCODE",
                    format!("code-barres déjà utilisé ligne {prev}"),
                ));
            } else if let Some(owner) = import_repo::barcode_owner(conn, bc).await?
                && current.is_none_or(|pk| pk.id != owner)
            {
                errors.push(RowError::new(
                    l.line,
                    Some(label("barcode")),
                    "BARCODE_TAKEN",
                    "code-barres déjà attribué à un autre conditionnement",
                ));
            }
        }
        for (name, _) in l.containers.iter().flatten() {
            let k = name.to_lowercase();
            if containers.contains_key(&k) {
                continue;
            }
            match import_repo::container_by_key(conn, name).await? {
                Some(id) => {
                    containers.insert(k, id);
                }
                None => errors.push(RowError::new(
                    l.line,
                    Some(label("containers")),
                    "UNKNOWN_CONTAINER",
                    format!("emballage inconnu : {name}"),
                )),
            }
        }
    }
    if existing.is_none() && g.lines.iter().filter(|l| l.units == 1).count() != 1 {
        errors.push(RowError::new(
            first.line,
            Some(label("units")),
            "BASE_REQUIRED",
            "un nouveau produit a exactement une ligne d'unité de base (1 unité)",
        ));
    }
    g.existing = existing.map(|p| (p, packagings));
    Ok(())
}

async fn category_id(
    conn: &mut PgConnection,
    name: &str,
    cache: &mut HashMap<String, Uuid>,
) -> AppResult<Uuid> {
    let k = name.to_lowercase();
    if let Some(id) = cache.get(&k) {
        return Ok(*id);
    }
    let id = match import_repo::category_by_name(conn, name).await? {
        Some(id) => id,
        None => catalog_repo::insert_category(conn, name).await?.id,
    };
    cache.insert(k, id);
    Ok(id)
}

async fn set_composition(
    conn: &mut PgConnection,
    packaging_id: Uuid,
    items: &[(String, i32)],
    containers: &HashMap<String, Uuid>,
) -> AppResult<()> {
    container_repo::clear_composition(conn, packaging_id).await?;
    for (name, qty) in items {
        if let Some(id) = containers.get(&name.to_lowercase()) {
            container_repo::add_composition(conn, packaging_id, *id, *qty).await?;
        }
    }
    Ok(())
}

async fn write_group(
    conn: &mut PgConnection,
    g: &Group,
    categories: &mut HashMap<String, Uuid>,
    containers: &HashMap<String, Uuid>,
) -> AppResult<()> {
    let first = &g.lines[0];
    let category = match &first.category {
        Some(c) => Some(category_id(conn, c, categories).await?),
        None => None,
    };
    // Unité de base d'abord, puis par facteur croissant.
    let mut lines: Vec<&Line> = g.lines.iter().collect();
    lines.sort_by_key(|l| l.units);

    let (product_id, packagings) = match &g.existing {
        None => {
            let kind = first.kind.unwrap_or(ProductKind::Product);
            let p = catalog_repo::insert_product(
                conn,
                NewProduct {
                    sku: &first.sku,
                    name: &first.name,
                    category_id: category,
                    kind: kind.as_str(),
                    is_alcoholic: first.alcoholic.unwrap_or(false),
                    track_stock: kind == ProductKind::Product,
                },
            )
            .await?;
            (p.id, Vec::new())
        }
        Some((p, pks)) => {
            let mut new = p.clone();
            new.name.clone_from(&first.name);
            if category.is_some() {
                new.category_id = category;
            }
            if let Some(a) = first.alcoholic {
                new.is_alcoholic = a;
            }
            catalog_repo::update_product(conn, &new).await?;
            (p.id, pks.clone())
        }
    };

    for l in lines {
        let current = packagings
            .iter()
            .find(|p| p.name.to_lowercase() == l.packaging.to_lowercase());
        let pk_id = match current {
            Some(old) => {
                let mut new = old.clone();
                new.name.clone_from(&l.packaging);
                if l.barcode.is_some() {
                    new.barcode.clone_from(&l.barcode);
                }
                if l.retail.is_some() {
                    new.price_retail = l.retail;
                }
                if l.wholesale.is_some() {
                    new.price_wholesale = l.wholesale;
                }
                if let Some(v) = l.sellable {
                    new.is_sellable = v;
                }
                if let Some(v) = l.purchasable {
                    new.is_purchasable = v;
                }
                // Changement de prix : historique tenu par le déclencheur de la table.
                catalog_repo::update_packaging(conn, &new).await?.id
            }
            None => {
                catalog_repo::insert_packaging(
                    conn,
                    NewPackaging {
                        product_id,
                        name: &l.packaging,
                        units_per_package: l.units,
                        is_base: l.units == 1,
                        barcode: l.barcode.as_deref(),
                        price_retail: l.retail,
                        price_wholesale: l.wholesale,
                        // Prix d'achat hors import catalogue : saisi dans l'écran produit.
                        purchase_price: None,
                        is_sellable: l.sellable.unwrap_or(true),
                        is_purchasable: l.purchasable.unwrap_or(true),
                    },
                )
                .await?
                .id
            }
        };
        if let Some(items) = &l.containers {
            set_composition(conn, pk_id, items, containers).await?;
        }
    }
    catalog_repo::touch_product(conn, product_id).await?;
    Ok(())
}
