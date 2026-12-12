//! Plan de comptes et affectations : résolution rôle → compte (`Chart`) et paramétrage Admin.

use std::collections::HashMap;

use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    dto::{
        accounting::{AccountView, CreateAccount, MappingView, SetMapping, UpdateAccount},
        common::required_text,
    },
    errors::{AppError, AppResult},
    middleware::auth::AuthUser,
    models::{accounting::AccountRole, user::Role},
    repositories::{
        accounting_repo as repo,
        audit_repo::{self, AuditEntry},
    },
    state::AppState,
};

const LABEL_MAX: usize = 120;

/// Compte résolu : numéro et intitulé.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountRef {
    pub number: String,
    pub label: String,
}

struct DepotInfo {
    id: Uuid,
    code: String,
    rank: i64,
}

struct TreasuryInfo {
    id: Uuid,
    is_safe: bool,
    name: String,
    rank: i64,
}

/// Plan de comptes et affectations chargés pour un calcul (lecture cohérente d'une connexion).
pub struct Chart {
    accounts: HashMap<String, String>,
    explicit: HashMap<(AccountRole, Option<Uuid>), String>,
    depots: Vec<DepotInfo>,
    depot_index: HashMap<Uuid, usize>,
    treasury: Vec<TreasuryInfo>,
    treasury_index: HashMap<Uuid, usize>,
    categories: Vec<(Uuid, String)>,
    category_index: HashMap<Uuid, usize>,
}

fn category_default(name: &str) -> &'static str {
    match name {
        "Loyer" => "6222",
        "Salaires" => "661",
        "Carburant" => "6042",
        "Électricité / eau" => "605",
        "Transport" => "6181",
        "Entretien" => "624",
        "Fournitures" => "6047",
        "Taxes" => "641",
        _ => "658",
    }
}

impl Chart {
    pub async fn load(conn: &mut PgConnection) -> AppResult<Chart> {
        let accounts = repo::list_accounts(conn)
            .await?
            .into_iter()
            .map(|a| (a.number, a.label))
            .collect();
        let mut explicit = HashMap::new();
        for (role, key, number) in repo::explicit_mappings(conn).await? {
            if let Some(role) = AccountRole::parse(&role) {
                explicit.insert((role, key), number);
            }
        }
        let depots: Vec<DepotInfo> = repo::depots_ranked(conn)
            .await?
            .into_iter()
            .map(|(id, code, rank)| DepotInfo { id, code, rank })
            .collect();
        let treasury: Vec<TreasuryInfo> = repo::treasury_ranked(conn)
            .await?
            .into_iter()
            .map(|(id, kind, name, rank)| TreasuryInfo {
                id,
                is_safe: kind == "safe",
                name,
                rank,
            })
            .collect();
        let categories = repo::expense_categories(conn).await?;
        Ok(Chart {
            depot_index: depots.iter().enumerate().map(|(i, d)| (d.id, i)).collect(),
            treasury_index: treasury
                .iter()
                .enumerate()
                .map(|(i, t)| (t.id, i))
                .collect(),
            category_index: categories
                .iter()
                .enumerate()
                .map(|(i, c)| (c.0, i))
                .collect(),
            accounts,
            explicit,
            depots,
            treasury,
            categories,
        })
    }

    /// Compte d'un rôle : affectation explicite, sinon défaut. Intitulé du plan si le numéro y
    /// figure, sinon intitulé dérivé. Clé inconnue (rôle à clé) : compte d'attente.
    pub fn account(&self, role: AccountRole, key: Option<Uuid>) -> AccountRef {
        self.resolve(role, key).0
    }

    /// Code du dépôt (vide si inconnu).
    /// Premier dépôt (rang 1) : porte les écritures bancaires sans dépôt (banque ↔ hors coffre).
    pub fn main_depot(&self) -> Option<Uuid> {
        self.depots.iter().min_by_key(|d| d.rank).map(|d| d.id)
    }

    pub fn depot_code(&self, depot_id: Uuid) -> String {
        self.depot_index
            .get(&depot_id)
            .map(|&i| self.depots[i].code.clone())
            .unwrap_or_default()
    }

    /// Défaut d'un rôle : (numéro, intitulé dérivé).
    fn default_for(&self, role: AccountRole, key: Option<Uuid>) -> (String, String) {
        let fallback = || {
            (
                AccountRole::Suspense
                    .default_number()
                    .unwrap_or("471")
                    .to_string(),
                AccountRole::Suspense.default_label().to_string(),
            )
        };
        let keyed = key.and_then(|k| match role {
            AccountRole::CashRegister => self.depot_index.get(&k).map(|&i| {
                let d = &self.depots[i];
                (format!("5711{:02}", d.rank), format!("Caisse {}", d.code))
            }),
            AccountRole::Treasury => self.treasury_index.get(&k).map(|&i| {
                let t = &self.treasury[i];
                if t.is_safe {
                    (format!("5712{:02}", t.rank), t.name.clone())
                } else {
                    (format!("5211{:02}", t.rank), format!("Banque {}", t.name))
                }
            }),
            AccountRole::ExpenseCategory => self.category_index.get(&k).map(|&i| {
                let name = &self.categories[i].1;
                (category_default(name).to_string(), name.clone())
            }),
            _ => None,
        });
        match role.default_number() {
            Some(n) => (n.to_string(), role.default_label().to_string()),
            None => keyed.unwrap_or_else(fallback),
        }
    }

    /// (compte, est_par_défaut).
    fn resolve(&self, role: AccountRole, key: Option<Uuid>) -> (AccountRef, bool) {
        let key = if role.is_keyed() { key } else { None };
        let (number, derived, is_default) = match self.explicit.get(&(role, key)) {
            Some(n) => (n.clone(), String::new(), false),
            None => {
                let (n, l) = self.default_for(role, key);
                (n, l, true)
            }
        };
        let label = self.accounts.get(&number).cloned().unwrap_or(derived);
        (AccountRef { number, label }, is_default)
    }

    fn view(&self, role: AccountRole, key: Option<Uuid>, key_label: Option<String>) -> MappingView {
        let (acc, is_default) = self.resolve(role, key);
        MappingView {
            role,
            key_id: key,
            key_label,
            account_number: acc.number,
            account_label: acc.label,
            is_default,
        }
    }

    fn key_label(&self, role: AccountRole, key: Uuid) -> Option<String> {
        match role {
            AccountRole::CashRegister => self
                .depot_index
                .get(&key)
                .map(|&i| self.depots[i].code.clone()),
            AccountRole::Treasury => self
                .treasury_index
                .get(&key)
                .map(|&i| self.treasury[i].name.clone()),
            AccountRole::ExpenseCategory => self
                .category_index
                .get(&key)
                .map(|&i| self.categories[i].1.clone()),
            _ => None,
        }
    }

    /// Comptes visés aujourd'hui par une affectation, explicite ou par défaut.
    pub fn targets(&self) -> std::collections::HashSet<String> {
        self.views().into_iter().map(|v| v.account_number).collect()
    }

    /// Une ligne par rôle sans clé, par dépôt, compte de trésorerie et catégorie de dépense.
    fn views(&self) -> Vec<MappingView> {
        let mut out = Vec::new();
        for role in AccountRole::ALL.into_iter().filter(|r| !r.is_keyed()) {
            out.push(self.view(role, None, None));
        }
        for d in &self.depots {
            out.push(self.view(AccountRole::CashRegister, Some(d.id), Some(d.code.clone())));
        }
        for t in &self.treasury {
            out.push(self.view(AccountRole::Treasury, Some(t.id), Some(t.name.clone())));
        }
        for (id, name) in &self.categories {
            out.push(self.view(AccountRole::ExpenseCategory, Some(*id), Some(name.clone())));
        }
        out
    }
}

/// Numéro de compte du plan : 2 à 12 chiffres.
pub(crate) fn is_valid_number(n: &str) -> bool {
    (2..=12).contains(&n.len()) && n.bytes().all(|b| b.is_ascii_digit())
}

// ─── Paramétrage (Admin) ────────────────────────────────────────────────────────────────────

/// `used` : affectation explicite, écriture figée, ou cible d'un rôle par défaut.
pub async fn list_accounts(state: &AppState, auth: &AuthUser) -> AppResult<Vec<AccountView>> {
    auth.require_role(&[Role::Admin])?;
    let mut conn = state.db.acquire().await?;
    let targets = Chart::load(&mut conn).await?.targets();
    let mut accounts = repo::list_accounts(&mut conn).await?;
    for a in &mut accounts {
        a.used |= targets.contains(&a.number);
    }
    Ok(accounts)
}

/// Sérialise les changements du plan avec la clôture (même verrou consultatif) : un compte ne
/// disparaît pas entre l'ajout des comptes dérivés par la clôture et ses écritures figées.
async fn lock_chart(tx: &mut PgConnection) -> AppResult<()> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext('accounting.close'))")
        .execute(tx)
        .await?;
    Ok(())
}

pub async fn create_account(
    state: &AppState,
    auth: &AuthUser,
    req: CreateAccount,
) -> AppResult<AccountView> {
    auth.require_role(&[Role::Admin])?;
    let number = req.number.trim().to_string();
    if !is_valid_number(&number) {
        return Err(AppError::BadRequest(
            "numéro de compte : 2 à 12 chiffres".into(),
        ));
    }
    let label = required_text("libellé", &req.label, LABEL_MAX)?;
    let mut tx = state.db.begin().await?;
    if !repo::insert_account(&mut tx, &number, &label).await? {
        return Err(AppError::Conflict(format!(
            "le compte {number} existe déjà"
        )));
    }
    audit(
        &mut tx,
        auth,
        "accounting.account",
        &number,
        None,
        Some(json!({"number": number, "label": label, "is_active": true})),
    )
    .await?;
    let view = repo::get_account(&mut tx, &number)
        .await?
        .ok_or_else(|| AppError::Internal("compte créé introuvable".into()))?;
    tx.commit().await?;
    Ok(view)
}

pub async fn update_account(
    state: &AppState,
    auth: &AuthUser,
    number: &str,
    req: UpdateAccount,
) -> AppResult<AccountView> {
    auth.require_role(&[Role::Admin])?;
    let mut tx = state.db.begin().await?;
    lock_chart(&mut tx).await?;
    let (old_label, old_active) = repo::lock_account(&mut tx, number)
        .await?
        .ok_or_else(|| AppError::NotFound("compte introuvable".into()))?;
    let label = match &req.label {
        Some(l) => required_text("libellé", l, LABEL_MAX)?,
        None => old_label.clone(),
    };
    let active = req.is_active.unwrap_or(old_active);
    if old_active
        && !active
        && (repo::is_mapped(&mut tx, number).await?
            || Chart::load(&mut tx).await?.targets().contains(number))
    {
        return Err(AppError::Conflict(
            "compte utilisé par une affectation (explicite ou par défaut) : réaffecter le rôle \
             avant désactivation"
                .into(),
        ));
    }
    repo::update_account(&mut tx, number, &label, active).await?;
    audit(
        &mut tx,
        auth,
        "accounting.account",
        number,
        Some(json!({"label": old_label, "is_active": old_active})),
        Some(json!({"label": label, "is_active": active})),
    )
    .await?;
    let view = repo::get_account(&mut tx, number)
        .await?
        .ok_or_else(|| AppError::Internal("compte modifié introuvable".into()))?;
    tx.commit().await?;
    Ok(view)
}

pub async fn delete_account(state: &AppState, auth: &AuthUser, number: &str) -> AppResult<()> {
    auth.require_role(&[Role::Admin])?;
    let mut tx = state.db.begin().await?;
    lock_chart(&mut tx).await?;
    let (label, active) = repo::lock_account(&mut tx, number)
        .await?
        .ok_or_else(|| AppError::NotFound("compte introuvable".into()))?;
    if repo::is_mapped(&mut tx, number).await?
        || repo::in_journal(&mut tx, number).await?
        || Chart::load(&mut tx).await?.targets().contains(number)
    {
        return Err(AppError::Conflict(
            "compte utilisé (affectation, défaut d'un rôle ou écriture) : suppression impossible"
                .into(),
        ));
    }
    repo::delete_account(&mut tx, number).await?;
    audit(
        &mut tx,
        auth,
        "accounting.account",
        number,
        Some(json!({"label": label, "is_active": active})),
        None,
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

pub async fn list_mappings(state: &AppState, auth: &AuthUser) -> AppResult<Vec<MappingView>> {
    auth.require_role(&[Role::Admin])?;
    let mut conn = state.db.acquire().await?;
    Ok(Chart::load(&mut conn).await?.views())
}

/// `account_number` absent = retour au défaut. Renvoie l'affectation effective.
pub async fn set_mapping(
    state: &AppState,
    auth: &AuthUser,
    req: SetMapping,
) -> AppResult<MappingView> {
    auth.require_role(&[Role::Admin])?;
    let role = req.role;
    let key = match (role.is_keyed(), req.key_id) {
        (true, Some(k)) => Some(k),
        (true, None) => {
            return Err(AppError::BadRequest(format!(
                "key_id requis pour le rôle {}",
                role.as_str()
            )));
        }
        (false, Some(_)) => {
            return Err(AppError::BadRequest(format!(
                "key_id interdit pour le rôle {}",
                role.as_str()
            )));
        }
        (false, None) => None,
    };
    let mut tx = state.db.begin().await?;
    if let Some(k) = key {
        let exists = match role {
            AccountRole::CashRegister => repo::depot_exists(&mut tx, k).await?,
            AccountRole::Treasury => repo::treasury_exists(&mut tx, k).await?,
            _ => repo::category_exists(&mut tx, k).await?,
        };
        if !exists {
            return Err(AppError::BadRequest("clé inconnue pour ce rôle".into()));
        }
    }
    let number = req.account_number.as_deref().map(str::trim);
    let old = match number.filter(|n| !n.is_empty()) {
        Some(n) => {
            match repo::share_lock_account(&mut tx, n).await? {
                Some(true) => {}
                Some(false) => {
                    return Err(AppError::BadRequest(format!("compte {n} inactif")));
                }
                None => return Err(AppError::BadRequest(format!("compte {n} inconnu"))),
            }
            let old = repo::mapping_of(&mut tx, role.as_str(), key).await?;
            repo::upsert_mapping(&mut tx, role.as_str(), key, n).await?;
            old
        }
        None => repo::delete_mapping(&mut tx, role.as_str(), key).await?,
    };
    audit(
        &mut tx,
        auth,
        "accounting.mapping",
        &match key {
            Some(k) => format!("{}:{k}", role.as_str()),
            None => role.as_str().to_string(),
        },
        Some(json!({"role": role, "key_id": key, "account_number": old})),
        Some(json!({"role": role, "key_id": key, "account_number": number.filter(|n| !n.is_empty())})),
    )
    .await?;
    let chart = Chart::load(&mut tx).await?;
    let key_label = key.and_then(|k| chart.key_label(role, k));
    let view = chart.view(role, key, key_label);
    tx.commit().await?;
    Ok(view)
}

async fn audit(
    tx: &mut PgConnection,
    auth: &AuthUser,
    action: &str,
    entity_id: &str,
    old: Option<serde_json::Value>,
    new: Option<serde_json::Value>,
) -> AppResult<()> {
    audit_repo::insert(
        tx,
        AuditEntry {
            user_id: Some(auth.id()),
            depot_id: None,
            action,
            entity_type: "accounting",
            entity_id: Some(entity_id.to_string()),
            old_values: old,
            new_values: new,
            reason: None,
            ip_address: None,
        },
    )
    .await?;
    Ok(())
}
