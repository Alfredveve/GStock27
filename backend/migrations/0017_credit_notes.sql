-- Avoirs : document correctif émis automatiquement, dans la transaction du retour, pour tout
-- retour sur une vente facturée. Un avoir par retour, numérotation continue par dépôt et par
-- année ({code}-AV{année}-{seq}), parties reprises de la facture, contenu figé. Immuables.
CREATE TABLE credit_notes (
    id             UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    depot_id       UUID NOT NULL REFERENCES depots (id) ON DELETE RESTRICT,
    number         TEXT NOT NULL UNIQUE,
    invoice_id     UUID NOT NULL REFERENCES invoices (id) ON DELETE RESTRICT,
    sale_return_id UUID NOT NULL UNIQUE REFERENCES sale_returns (id) ON DELETE RESTRICT,
    customer_id    UUID NOT NULL REFERENCES customers (id) ON DELETE RESTRICT,
    issued_by      UUID NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    issued_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    seller         JSONB NOT NULL,
    buyer          JSONB NOT NULL,
    invoice_number TEXT NOT NULL,
    return_number  TEXT NOT NULL,
    sale_number    TEXT NOT NULL,
    reason         TEXT NOT NULL,
    refund_method  TEXT NOT NULL CHECK (refund_method IN ('cash', 'credit', 'other')),
    total          NUMERIC NOT NULL CHECK (total >= 0)
);
CREATE INDEX credit_notes_depot_issued_idx ON credit_notes (depot_id, issued_at);
CREATE INDEX credit_notes_invoice_idx ON credit_notes (invoice_id);
CREATE INDEX credit_notes_customer_idx ON credit_notes (customer_id);

CREATE TABLE credit_note_lines (
    id             UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    credit_note_id UUID NOT NULL REFERENCES credit_notes (id) ON DELETE RESTRICT,
    line_no        INTEGER NOT NULL CHECK (line_no > 0),
    product_name   TEXT NOT NULL,
    packaging_name TEXT NOT NULL,
    quantity       BIGINT NOT NULL CHECK (quantity > 0),
    unit_price     NUMERIC NOT NULL CHECK (unit_price >= 0),
    -- Part remboursée de la ligne facturée (prorata exact du retour, remise incluse).
    amount         NUMERIC NOT NULL CHECK (amount >= 0),
    UNIQUE (credit_note_id, line_no)
);

CREATE FUNCTION forbid_credit_note_change() RETURNS trigger AS $$
BEGIN
    RAISE EXCEPTION 'avoir figé : modification interdite' USING ERRCODE = 'check_violation';
END;
$$ LANGUAGE plpgsql;
CREATE TRIGGER credit_notes_immutable BEFORE UPDATE OR DELETE ON credit_notes
    FOR EACH ROW EXECUTE FUNCTION forbid_credit_note_change();
CREATE TRIGGER credit_note_lines_immutable BEFORE UPDATE OR DELETE ON credit_note_lines
    FOR EACH ROW EXECUTE FUNCTION forbid_credit_note_change();
