-- 0023 : devise unique de l'installation (paramètre Admin), figée sur factures et avoirs,
-- versements de commission à la décimale de la devise.

CREATE TABLE currency_settings (
    id             BOOLEAN PRIMARY KEY DEFAULT TRUE CHECK (id),   -- une seule ligne
    code           TEXT NOT NULL CHECK (code ~ '^[A-Z]{3}$'),
    label          TEXT NOT NULL CHECK (length(btrim(label)) BETWEEN 1 AND 8),
    decimals       SMALLINT NOT NULL CHECK (decimals BETWEEN 0 AND 4),
    denominations  NUMERIC[] NOT NULL CHECK (cardinality(denominations) BETWEEN 1 AND 20),
    updated_at     TIMESTAMPTZ NOT NULL DEFAULT now()
);
INSERT INTO currency_settings (code, label, decimals, denominations)
VALUES ('XOF', 'FCFA', 0, '{10000,5000,2000,1000,500,250,200,100,50,25,10,5}');
CREATE TRIGGER currency_settings_set_updated_at BEFORE UPDATE ON currency_settings
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

-- Devise figée à l'émission (ajout de colonnes : aucune ligne réécrite, triggers non déclenchés).
ALTER TABLE invoices
    ADD COLUMN currency_code  TEXT NOT NULL DEFAULT 'XOF',
    ADD COLUMN currency_label TEXT NOT NULL DEFAULT 'FCFA';
ALTER TABLE credit_notes
    ADD COLUMN currency_code  TEXT NOT NULL DEFAULT 'XOF',
    ADD COLUMN currency_label TEXT NOT NULL DEFAULT 'FCFA';

-- Versement tronqué aux décimales de la devise (et non plus à l'entier).
ALTER TABLE commission_payouts DROP CONSTRAINT commission_payouts_amount_check;
ALTER TABLE commission_payouts ADD CONSTRAINT commission_payouts_amount_check
    CHECK (amount > 0 AND amount = trunc(amount, 4));
