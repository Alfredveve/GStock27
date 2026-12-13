-- Reprise des données : soldes d'ouverture (type `opening`), en-têtes d'import, journal `AN`.

CREATE TABLE data_imports (
    id          UUID PRIMARY KEY,
    kind        TEXT NOT NULL CHECK (kind IN ('products', 'customers', 'suppliers', 'stock', 'containers')),
    depot_id    UUID REFERENCES depots (id) ON DELETE RESTRICT,
    user_id     UUID NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    file_hash   TEXT NOT NULL,
    row_count   INT NOT NULL CHECK (row_count >= 0),
    summary     JSONB NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX data_imports_created_at_idx ON data_imports (created_at);

-- Stock : entrée valorisée de reprise.
ALTER TABLE stock_movements DROP CONSTRAINT stock_movements_movement_type_check;
ALTER TABLE stock_movements ADD CONSTRAINT stock_movements_movement_type_check CHECK (movement_type IN (
    'adjustment', 'unpack', 'receipt', 'sale', 'sale_cancel', 'sale_return', 'purchase_return',
    'transfer_in', 'transfer_out', 'inventory', 'opening'));

-- Clients : solde d'ouverture signé (négatif = avoir).
ALTER TABLE customer_ledger DROP CONSTRAINT customer_ledger_entry_type_check;
ALTER TABLE customer_ledger ADD CONSTRAINT customer_ledger_entry_type_check
    CHECK (entry_type IN ('sale_credit', 'payment', 'sale_cancel', 'sale_return', 'opening'));
ALTER TABLE customer_ledger DROP CONSTRAINT customer_ledger_sign;
ALTER TABLE customer_ledger ADD CONSTRAINT customer_ledger_sign CHECK (
    (entry_type = 'sale_credit' AND amount > 0)
    OR (entry_type IN ('payment', 'sale_cancel', 'sale_return') AND amount < 0)
    OR (entry_type = 'opening' AND amount <> 0)
);

-- Fournisseurs : solde d'ouverture signé (négatif = avance).
ALTER TABLE supplier_ledger DROP CONSTRAINT supplier_ledger_entry_type_check;
ALTER TABLE supplier_ledger ADD CONSTRAINT supplier_ledger_entry_type_check
    CHECK (entry_type IN ('purchase', 'payment', 'opening'));
ALTER TABLE supplier_ledger DROP CONSTRAINT supplier_ledger_sign;
ALTER TABLE supplier_ledger ADD CONSTRAINT supplier_ledger_sign CHECK (
    (entry_type = 'purchase' AND amount > 0)
    OR (entry_type = 'payment' AND amount < 0)
    OR (entry_type = 'opening' AND amount <> 0)
);

-- Emballages : vides au dépôt (sans tiers) ou solde d'un seul tiers, toujours positif.
ALTER TABLE container_movements DROP CONSTRAINT container_movements_movement_type_check;
ALTER TABLE container_movements ADD CONSTRAINT container_movements_movement_type_check CHECK (movement_type IN
    ('customer_out', 'customer_return', 'supplier_in', 'supplier_return', 'adjustment', 'exchange',
     'sale_cancel', 'deposit_refund', 'opening'));
ALTER TABLE container_movements DROP CONSTRAINT container_movements_party;
ALTER TABLE container_movements ADD CONSTRAINT container_movements_party CHECK (
    (movement_type IN ('customer_out', 'customer_return') AND customer_id IS NOT NULL AND supplier_id IS NULL)
    OR (movement_type IN ('supplier_in', 'supplier_return') AND supplier_id IS NOT NULL AND customer_id IS NULL)
    OR (movement_type IN ('adjustment', 'exchange') AND customer_id IS NULL AND supplier_id IS NULL AND party_delta = 0)
    OR (movement_type = 'deposit_refund' AND customer_id IS NULL AND supplier_id IS NULL
        AND party_delta = 0 AND empty_delta > 0)
    OR (movement_type = 'sale_cancel' AND supplier_id IS NULL AND (customer_id IS NOT NULL OR party_delta = 0))
    OR (movement_type = 'opening' AND customer_id IS NULL AND supplier_id IS NULL
        AND party_delta = 0 AND empty_delta > 0)
    OR (movement_type = 'opening' AND num_nonnulls(customer_id, supplier_id) = 1
        AND empty_delta = 0 AND party_delta > 0)
);

-- Trésorerie : solde d'ouverture (crédit du compte).
ALTER TABLE treasury_movements DROP CONSTRAINT treasury_movements_movement_type_check;
ALTER TABLE treasury_movements ADD CONSTRAINT treasury_movements_movement_type_check CHECK (movement_type IN
    ('session_open', 'session_close', 'cash_in', 'cash_out', 'transfer_out', 'transfer_in', 'expense',
     'expense_reversal', 'bank_in', 'bank_out', 'adjustment', 'opening'));
ALTER TABLE treasury_movements DROP CONSTRAINT treasury_movements_sign;
ALTER TABLE treasury_movements ADD CONSTRAINT treasury_movements_sign CHECK (
    (movement_type IN ('session_close', 'cash_out', 'transfer_in', 'expense_reversal', 'bank_in', 'opening')
        AND amount > 0)
    OR (movement_type IN ('session_open', 'cash_in', 'transfer_out', 'expense', 'bank_out') AND amount < 0)
    OR movement_type = 'adjustment'
);

-- Comptabilité : journal des à-nouveaux de reprise.
ALTER TABLE journal_entries DROP CONSTRAINT journal_entries_journal_check;
ALTER TABLE journal_entries ADD CONSTRAINT journal_entries_journal_check
    CHECK (journal IN ('AN', 'VE', 'AC', 'CA', 'BQ', 'OD'));

INSERT INTO accounting_accounts (number, label) VALUES ('4719', 'Reprise des soldes d''ouverture')
    ON CONFLICT (number) DO NOTHING;
