"""Amorce la base de scan HawkScan via l'API (instance `.env.scan`, base vide sauf `scan_admin`).

Crée un jeu cohérent (dépôts, produit, client, fournisseur, ventes, facture, avoir, achat...)
puis écrit les identifiants `SCAN_*_ID` dans `.env.scan`, repris par `stackhawk.yml`
(`openApiConf.customVariables`) pour que les routes `/{id}` atteignent de vraies ressources.

Usage (depuis backend/) : python scripts/seed_scan.py   — à relancer sur une base de scan vide.
"""

import json
import secrets
import sys
import urllib.error
import urllib.request
from datetime import date, timedelta
from pathlib import Path

ENV_FILE = Path(__file__).resolve().parent.parent / ".env.scan"


def load_env() -> dict:
    env = {}
    for line in ENV_FILE.read_text(encoding="utf-8").splitlines():
        if "=" in line and not line.lstrip().startswith("#"):
            k, v = line.split("=", 1)
            env[k.strip()] = v.strip()
    return env


ENV = load_env()
BASE = ENV["APP_HOST"].rstrip("/") + "/api/v1"
TOKEN = ""


def call(method: str, path: str, body=None):
    data = None if body is None else json.dumps(body).encode()
    req = urllib.request.Request(BASE + path, data=data, method=method)
    req.add_header("Content-Type", "application/json")
    if TOKEN:
        req.add_header("Authorization", "Bearer " + TOKEN)
    try:
        with urllib.request.urlopen(req) as res:
            raw = res.read()
            return json.loads(raw) if raw else None
    except urllib.error.HTTPError as e:
        sys.exit(f"{method} {path} -> {e.code} {e.read().decode(errors='replace')}")


def ident(resp, *keys: str) -> str:
    """`id` de la réponse, ou de la première sous-ressource nommée dans `keys`."""
    for k in keys:
        if isinstance(resp, dict) and isinstance(resp.get(k), dict) and "id" in resp[k]:
            return resp[k]["id"]
    if isinstance(resp, dict) and "id" in resp:
        return resp["id"]
    sys.exit(f"id introuvable dans {json.dumps(resp)[:300]}")


def key() -> str:
    return "seed-" + secrets.token_hex(8)


def main() -> None:
    global TOKEN
    login = call("POST", "/auth/login", {"username": ENV["SCAN_USERNAME"], "password": ENV["SCAN_PASSWORD"]})
    TOKEN = login["access_token"]
    ids = {"ADMIN": login["user"]["id"]}

    staff_pw = secrets.token_urlsafe(18)
    depot = call("POST", "/depots", {"code": "SCAN", "name": "Dépôt scan"})
    depot2 = call("POST", "/depots", {"code": "SCAN2", "name": "Dépôt scan 2"})
    ids["DEPOT"], ids["DEPOT2"] = depot["id"], depot2["id"]
    staff = call("POST", "/users", {
        "username": "scan_staff", "full_name": "Vendeur scan", "password": staff_pw,
        "role": "staff", "depot_ids": [ids["DEPOT"]],
    })
    ids["USER"] = staff["id"]

    # Coffre du dépôt alimenté (fond de caisse, dépenses).
    safe = next(a for a in call("GET", "/treasury/accounts")
                if a.get("depot_id") == ids["DEPOT"])
    ids["SAFE"] = safe["id"]
    call("POST", f"/treasury/accounts/{ids['SAFE']}/entries", {
        "idempotency_key": key(), "kind": "adjustment", "amount": "500000", "reason": "amorçage scan",
    })

    category = call("POST", "/categories", {"name": "Bières"})
    ids["CATEGORY"] = category["id"]
    product = call("POST", "/products", {
        "sku": "SCAN-001", "name": "Bière scan 65cl", "category_id": ids["CATEGORY"],
        "base_unit": {"name": "Bouteille", "price_retail": "1000", "price_wholesale": "900"},
        "packagings": [{"name": "Casier 24", "units_per_package": 24,
                        "price_retail": "22000", "price_wholesale": "21000"}],
    })
    ids["PRODUCT"] = ident(product, "product")
    ids["PACKAGING"] = product["packagings"][0]["id"]
    container = call("POST", "/containers", {"code": "CAS", "name": "Casier", "deposit_price": "3000"})
    ids["CONTAINER"] = container["id"]

    customer = call("POST", "/customers", {"code": "C-SCAN", "name": "Client scan", "credit_limit": "100000"})
    ids["CUSTOMER"] = customer["id"]
    supplier = call("POST", "/suppliers", {"code": "F-SCAN", "name": "Fournisseur scan"})
    ids["SUPPLIER"] = supplier["id"]

    purchase = call("POST", f"/depots/{ids['DEPOT']}/purchases", {
        "idempotency_key": key(), "supplier_id": ids["SUPPLIER"],
        "lines": [{"packaging_id": ids["PACKAGING"], "quantity": 20, "unit_cost": "18000"}],
    })
    ids["PURCHASE"] = ident(purchase, "purchase")
    order = call("POST", f"/depots/{ids['DEPOT']}/purchase-orders", {
        "idempotency_key": key(), "supplier_id": ids["SUPPLIER"],
        "lines": [{"packaging_id": ids["PACKAGING"], "quantity": 5, "unit_cost": "18000"}],
    })
    ids["PURCHASE_ORDER"] = ident(order, "order", "purchase_order")

    session = call("POST", f"/depots/{ids['DEPOT']}/cash-sessions", {"opening_float": "10000"})
    ids["CASH_SESSION"] = ident(session, "session")

    def sale(customer_id=None):
        return call("POST", f"/depots/{ids['DEPOT']}/sales", {
            "idempotency_key": key(), "customer_id": customer_id,
            "lines": [{"packaging_id": ids["PACKAGING"], "quantity": 1}],
            "payments": [{"method": "cash", "amount": "22000"}],
        })

    invoiced = ident(sale(ids["CUSTOMER"]), "sale")
    ids["SALE"] = ident(sale(ids["CUSTOMER"]), "sale")
    invoice = call("POST", f"/sales/{invoiced}/invoice", {})
    ids["INVOICE"] = ident(invoice, "invoice")
    ret = call("POST", f"/sales/{invoiced}/returns", {
        "idempotency_key": key(), "reason": "amorçage scan", "refund_method": "cash",
        "lines": [{"sale_line_id": call("GET", f"/sales/{invoiced}")["lines"][0]["id"],
                   "quantity": 1, "restock": True}],
    })
    ids["CREDIT_NOTE"] = (ret.get("credit_note_id") or ret.get("return", {}).get("credit_note_id"))

    quote = call("POST", f"/depots/{ids['DEPOT']}/quotes", {
        "idempotency_key": key(), "customer_id": ids["CUSTOMER"],
        "valid_until": (date.today() + timedelta(days=30)).isoformat(),
        "lines": [{"packaging_id": ids["PACKAGING"], "quantity": 2}],
    })
    ids["QUOTE"] = ident(quote, "quote")

    transfer = call("POST", f"/depots/{ids['DEPOT']}/transfers", {
        "idempotency_key": key(), "dest_depot_id": ids["DEPOT2"],
        "lines": [{"packaging_id": ids["PACKAGING"], "quantity": 1}],
    })
    ids["TRANSFER"] = ident(transfer, "transfer")

    expense_category = call("GET", "/expense-categories")[0]
    ids["EXPENSE_CATEGORY"] = expense_category["id"]
    expense = call("POST", f"/depots/{ids['DEPOT']}/expenses", {
        "idempotency_key": key(), "category_id": ids["EXPENSE_CATEGORY"], "amount": "5000",
        "payee": "Transporteur", "reason": "amorçage scan",
    })
    ids["EXPENSE"] = ident(expense, "expense")

    inventory = call("POST", f"/depots/{ids['DEPOT2']}/inventories", {"notes": "amorçage scan"})
    ids["INVENTORY"] = ident(inventory, "inventory")

    TOKEN, saved = "", TOKEN
    call("POST", "/auth/password-reset-requests", {"username": "scan_staff"})
    TOKEN = saved
    ids["RESET_REQUEST"] = call("GET", "/password-reset-requests")[0]["id"]

    missing = [k for k, v in ids.items() if not v]
    if missing:
        sys.exit(f"identifiants manquants : {missing}")

    lines = [l for l in ENV_FILE.read_text(encoding="utf-8").splitlines()
             if not l.startswith("SCAN_") or l.startswith(("SCAN_USERNAME=", "SCAN_PASSWORD="))]
    lines += [f"SCAN_{k}_ID={v}" for k, v in ids.items()]
    ENV_FILE.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"{len(ids)} identifiants écrits dans {ENV_FILE.name}")


if __name__ == "__main__":
    main()
