-- Factures émises depuis une vente : une par vente, numérotation continue par dépôt et par année
-- ({code}-F{année}-{seq}, compteur verrouillé dans la transaction d'émission : pas de trou),
-- contenu figé à l'émission (émetteur, client, lignes, montants, paiements). Immuables.
CREATE TABLE invoices (
    id             UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    depot_id       UUID NOT NULL REFERENCES depots (id) ON DELETE RESTRICT,
    number         TEXT NOT NULL UNIQUE,
    sale_id        UUID NOT NULL UNIQUE REFERENCES sales (id) ON DELETE RESTRICT,
    customer_id    UUID NOT NULL REFERENCES customers (id) ON DELETE RESTRICT,
    issued_by      UUID NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    issued_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    -- Instantané : {code, name, address, phone} du dépôt et du client à l'émission.
    seller         JSONB NOT NULL,
    buyer          JSONB NOT NULL,
    sale_number    TEXT NOT NULL,
    sale_date      TIMESTAMPTZ NOT NULL,
    price_type     TEXT NOT NULL CHECK (price_type IN ('retail', 'wholesale')),
    subtotal       NUMERIC NOT NULL CHECK (subtotal >= 0),
    discount_total NUMERIC NOT NULL CHECK (discount_total >= 0),
    total          NUMERIC NOT NULL CHECK (total >= 0),
    deposit_total  NUMERIC NOT NULL CHECK (deposit_total >= 0),
    paid_total     NUMERIC NOT NULL CHECK (paid_total >= 0),
    change_due     NUMERIC NOT NULL CHECK (change_due >= 0),
    -- Part portée au compte client (reste dû à l'émission).
    credit_total   NUMERIC NOT NULL CHECK (credit_total >= 0),
    -- [{method, amount, reference}]
    payments       JSONB NOT NULL,
    CONSTRAINT invoices_total_consistent CHECK (total = subtotal - discount_total)
);
CREATE INDEX invoices_depot_issued_idx ON invoices (depot_id, issued_at);
CREATE INDEX invoices_customer_idx ON invoices (customer_id);

CREATE TABLE invoice_lines (
    id             UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    invoice_id     UUID NOT NULL REFERENCES invoices (id) ON DELETE RESTRICT,
    line_no        INTEGER NOT NULL CHECK (line_no > 0),
    product_name   TEXT NOT NULL,
    packaging_name TEXT NOT NULL,
    quantity       BIGINT NOT NULL CHECK (quantity > 0),
    unit_price     NUMERIC NOT NULL CHECK (unit_price >= 0),
    discount       NUMERIC NOT NULL CHECK (discount >= 0),
    line_total     NUMERIC NOT NULL CHECK (line_total >= 0),
    UNIQUE (invoice_id, line_no),
    CONSTRAINT invoice_lines_total_consistent CHECK (line_total = unit_price * quantity - discount)
);

-- Factures figées : ni modification ni suppression.
CREATE FUNCTION forbid_invoice_change() RETURNS trigger AS $$
BEGIN
    RAISE EXCEPTION 'facture figée : modification interdite' USING ERRCODE = 'check_violation';
END;
$$ LANGUAGE plpgsql;
CREATE TRIGGER invoices_immutable BEFORE UPDATE OR DELETE ON invoices
    FOR EACH ROW EXECUTE FUNCTION forbid_invoice_change();
CREATE TRIGGER invoice_lines_immutable BEFORE UPDATE OR DELETE ON invoice_lines
    FOR EACH ROW EXECUTE FUNCTION forbid_invoice_change();
