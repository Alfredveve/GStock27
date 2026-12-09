-- 0020 : commissions vendeurs = % de la marge, calculées à la lecture (ventes, annulations et
-- retours, chacun à sa date ; taux en vigueur à la date de la vente d'origine), versées chaque
-- mois en espèces. Fuseau des mois et des dates d'effet : BUSINESS_TIMEZONE (configuration).

CREATE TABLE seller_commission_rates (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id         UUID NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    rate            NUMERIC NOT NULL CHECK (rate >= 0 AND rate <= 100),   -- % de la marge
    effective_from  DATE NOT NULL,
    set_by          UUID NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (user_id, effective_from)
);

CREATE TABLE commission_payouts (
    id                  UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    depot_id            UUID NOT NULL REFERENCES depots (id) ON DELETE RESTRICT,
    seller_id           UUID NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    period              DATE NOT NULL CHECK (extract(day FROM period) = 1),   -- 1er du mois
    amount              NUMERIC NOT NULL CHECK (amount > 0 AND amount = trunc(amount)),
    due_before          NUMERIC NOT NULL CHECK (due_before >= amount),   -- solde dû exact figé
    user_id             UUID NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    cash_session_id     UUID NOT NULL REFERENCES cash_sessions (id) ON DELETE RESTRICT,
    notes               TEXT,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (depot_id, seller_id, period)
);
CREATE INDEX commission_payouts_seller_idx ON commission_payouts (seller_id, period);

CREATE FUNCTION commission_payouts_immutable() RETURNS trigger AS $$
BEGIN
    RAISE EXCEPTION 'commission_payouts est en ajout seul (% interdit)', TG_OP;
END;
$$ LANGUAGE plpgsql;
CREATE TRIGGER commission_payouts_no_update_delete BEFORE UPDATE OR DELETE ON commission_payouts
    FOR EACH ROW EXECUTE FUNCTION commission_payouts_immutable();
CREATE TRIGGER commission_payouts_no_truncate BEFORE TRUNCATE ON commission_payouts
    FOR EACH STATEMENT EXECUTE FUNCTION commission_payouts_immutable();

-- Caisse : versement de commission (sortie).
ALTER TABLE cash_movements DROP CONSTRAINT cash_movements_movement_type_check;
ALTER TABLE cash_movements ADD CONSTRAINT cash_movements_movement_type_check CHECK (movement_type IN
    ('opening_float', 'sale', 'refund', 'cash_in', 'cash_out', 'customer_payment', 'supplier_payment',
     'deposit_refund', 'commission_payout'));
ALTER TABLE cash_movements DROP CONSTRAINT cash_movements_sign;
ALTER TABLE cash_movements ADD CONSTRAINT cash_movements_sign CHECK (
    (movement_type IN ('opening_float', 'sale', 'cash_in', 'customer_payment') AND amount > 0)
    OR (movement_type IN ('refund', 'cash_out', 'supplier_payment', 'deposit_refund',
                          'commission_payout') AND amount < 0)
);
