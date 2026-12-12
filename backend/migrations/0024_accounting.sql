-- 0024 : comptabilité SYSCOHADA. Plan de comptes et affectations paramétrables (Admin) ; périodes
-- closes, écritures et lignes figées à la clôture mensuelle (immuables, copies : aucune clé
-- étrangère vers le plan de comptes depuis journal_lines).

CREATE TABLE accounting_accounts (
    number      TEXT PRIMARY KEY CHECK (number ~ '^[0-9]{2,12}$'),
    label       TEXT NOT NULL CHECK (btrim(label) <> '' AND length(label) <= 120),
    is_active   BOOLEAN NOT NULL DEFAULT true,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE TRIGGER accounting_accounts_set_updated_at BEFORE UPDATE ON accounting_accounts
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

INSERT INTO accounting_accounts (number, label) VALUES
    ('31', 'Marchandises'),
    ('401', 'Fournisseurs, dettes en compte'),
    ('411', 'Clients'),
    ('4194', 'Clients, dettes pour emballages et matériels consignés'),
    ('471', 'Comptes d''attente'),
    ('4718', 'Comptes d''attente, remboursements hors caisse'),
    ('5851', 'Virements de fonds, mobile money'),
    ('5852', 'Virements de fonds, carte bancaire'),
    ('5853', 'Virements de fonds, virement bancaire'),
    ('601', 'Achats de marchandises'),
    ('6031', 'Variations des stocks de marchandises'),
    ('6042', 'Matières combustibles'),
    ('6047', 'Fournitures de bureau'),
    ('605', 'Autres achats (eau, électricité)'),
    ('6181', 'Voyages et déplacements'),
    ('6222', 'Locations de bâtiments'),
    ('624', 'Entretien, réparations et maintenance'),
    ('641', 'Impôts et taxes directs'),
    ('658', 'Charges diverses'),
    ('6588', 'Autres charges diverses, manquants de caisse'),
    ('661', 'Rémunérations directes versées au personnel'),
    ('6612', 'Commissions'),
    ('701', 'Ventes de marchandises'),
    ('706', 'Services vendus');

-- Affectation explicite rôle (+ clé : dépôt, compte de trésorerie, catégorie de dépense) → compte.
-- Absence de ligne = compte par défaut calculé par le service.
CREATE TABLE accounting_mappings (
    role            TEXT NOT NULL,
    key_id          UUID,
    account_number  TEXT NOT NULL REFERENCES accounting_accounts (number) ON DELETE RESTRICT,
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE NULLS NOT DISTINCT (role, key_id)
);
CREATE TRIGGER accounting_mappings_set_updated_at BEFORE UPDATE ON accounting_mappings
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

-- Clôture mensuelle : mois figés, écritures numérotées et lignes (copies : numéros et intitulés
-- de compte figés, dépôt par son code).
CREATE TABLE accounting_periods (
    period       DATE PRIMARY KEY CHECK (extract(day FROM period) = 1),
    closed_at    TIMESTAMPTZ NOT NULL,
    closed_by    UUID NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    entry_count  INT NOT NULL,
    debit_total  NUMERIC NOT NULL
);

CREATE TABLE journal_entries (
    id           UUID PRIMARY KEY,
    period       DATE NOT NULL REFERENCES accounting_periods (period) ON DELETE RESTRICT,
    journal      TEXT NOT NULL CHECK (journal IN ('VE', 'AC', 'CA', 'BQ', 'OD')),
    year         INT NOT NULL,
    seq          INT NOT NULL,
    number       TEXT NOT NULL UNIQUE,
    entry_date   DATE NOT NULL,
    posted_at    TIMESTAMPTZ NOT NULL,
    depot_id     UUID NOT NULL REFERENCES depots (id) ON DELETE RESTRICT,
    depot_code   TEXT NOT NULL,
    piece        TEXT NOT NULL,
    label        TEXT NOT NULL,
    source_type  TEXT NOT NULL,
    source_id    TEXT NOT NULL,
    UNIQUE (journal, year, seq)
);
CREATE INDEX journal_entries_period_idx ON journal_entries (period, journal, seq);

CREATE TABLE journal_lines (
    entry_id       UUID NOT NULL REFERENCES journal_entries (id) ON DELETE RESTRICT,
    line_no        INT NOT NULL,
    account_number TEXT NOT NULL,
    account_label  TEXT NOT NULL,
    auxiliary      TEXT,
    label          TEXT NOT NULL,
    debit          NUMERIC NOT NULL CHECK (debit >= 0),
    credit         NUMERIC NOT NULL CHECK (credit >= 0),
    PRIMARY KEY (entry_id, line_no),
    CHECK ((debit > 0) <> (credit > 0))
);
CREATE INDEX journal_lines_account_idx ON journal_lines (account_number);

-- Périodes et écritures figées : ni modification ni suppression.
CREATE FUNCTION forbid_journal_change() RETURNS trigger AS $$
BEGIN
    RAISE EXCEPTION 'écriture comptable figée : modification interdite' USING ERRCODE = 'check_violation';
END;
$$ LANGUAGE plpgsql;
CREATE TRIGGER accounting_periods_immutable BEFORE UPDATE OR DELETE ON accounting_periods
    FOR EACH ROW EXECUTE FUNCTION forbid_journal_change();
CREATE TRIGGER journal_entries_immutable BEFORE UPDATE OR DELETE ON journal_entries
    FOR EACH ROW EXECUTE FUNCTION forbid_journal_change();
CREATE TRIGGER journal_lines_immutable BEFORE UPDATE OR DELETE ON journal_lines
    FOR EACH ROW EXECUTE FUNCTION forbid_journal_change();
