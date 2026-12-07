-- 0009 : transferts de stock entre dépôts (immédiats : sortie source + entrée destination
-- dans la même transaction, valeur exacte au CUMP source). Numéro {code_source}-T{année}-{seq:06}.

CREATE TABLE stock_transfers (
    id                  UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    number              TEXT NOT NULL UNIQUE,
    source_depot_id     UUID NOT NULL REFERENCES depots (id) ON DELETE RESTRICT,
    dest_depot_id       UUID NOT NULL REFERENCES depots (id) ON DELETE RESTRICT,
    status              TEXT NOT NULL DEFAULT 'completed' CHECK (status IN ('completed')),
    total_value         NUMERIC NOT NULL CHECK (total_value >= 0),
    user_id             UUID NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    stock_operation_id  UUID NOT NULL,
    notes               TEXT,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at          TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT stock_transfers_distinct_depots CHECK (source_depot_id <> dest_depot_id)
);
CREATE INDEX stock_transfers_source_idx ON stock_transfers (source_depot_id, created_at);
CREATE INDEX stock_transfers_dest_idx ON stock_transfers (dest_depot_id, created_at);
CREATE TRIGGER stock_transfers_set_updated_at BEFORE UPDATE ON stock_transfers
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TABLE stock_transfer_lines (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    transfer_id     UUID NOT NULL REFERENCES stock_transfers (id) ON DELETE RESTRICT,
    line_no         INTEGER NOT NULL CHECK (line_no > 0),
    product_id      UUID NOT NULL REFERENCES products (id) ON DELETE RESTRICT,
    packaging_id    UUID NOT NULL REFERENCES product_packagings (id) ON DELETE RESTRICT,
    quantity        BIGINT NOT NULL CHECK (quantity > 0),
    quantity_base   BIGINT NOT NULL CHECK (quantity_base > 0),
    value           NUMERIC NOT NULL CHECK (value >= 0),   -- valeur exacte transférée
    UNIQUE (transfer_id, line_no)
);
