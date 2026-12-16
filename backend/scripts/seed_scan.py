"""Amorce la base de scan HawkScan via l'API (instance `.env.scan`, base vide sauf `scan_admin`).

Crée un jeu cohérent (dépôts, produit, client, fournisseur, ventes, facture, avoir, achat...)
puis écrit les identifiants `SCAN_*_ID` dans `.env.scan`, repris par `stackhawk.yml`
(`openApiConf.customVariables`) pour que les routes `/{id}` atteignent de vraies ressources.

Écrit aussi `scan-reads.har` (requêtes de lecture valides, chargées par `hawk.spider.har`).

Usage (depuis backend/) : python scripts/seed_scan.py   — à relancer sur une base de scan vide.
                          python scripts/seed_scan.py --har   — HAR seul, base déjà amorcée.
"""

import json
import secrets
import sys
import urllib.error
import urllib.parse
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
    write_har(ids)


# --- Requêtes de lecture pré-construites (HAR) ---------------------------------------------
# HawkScan ignore `customVariables` pour les paramètres de requête des routes à paramètre de
# chemin et y envoie des valeurs inventées (dates doublement encodées, énumérations fausses) :
# 400 avant toute logique métier. Le HAR fournit une requête GET valide par route de lecture
# (tous ses paramètres renseignés, donc chacun devient un vecteur d'injection).

SPEC_FILE = Path(__file__).resolve().parent.parent / "openapi.json"
HAR_FILE = Path(__file__).resolve().parent.parent / "scan-reads.har"

# Paramètre (chemin ou requête) → clé de `ids` (SCAN_<clé>_ID).
ID_PARAMS = {
    "depot_id": "DEPOT", "user_id": "USER", "seller_id": "ADMIN", "account_id": "SAFE",
    "category_id": "CATEGORY", "product_id": "PRODUCT", "packaging_id": "PACKAGING",
    "container_id": "CONTAINER", "cash_session_id": "CASH_SESSION", "customer_id": "CUSTOMER",
    "supplier_id": "SUPPLIER", "sale_id": "SALE", "quote_id": "QUOTE", "invoice_id": "INVOICE",
    "credit_note_id": "CREDIT_NOTE", "purchase_id": "PURCHASE",
    "purchase_order_id": "PURCHASE_ORDER", "transfer_id": "TRANSFER", "inventory_id": "INVENTORY",
    "expense_id": "EXPENSE", "entity_id": "SALE",
}


def text_values() -> dict:
    today = date.today()
    prev = (today.replace(day=1) - timedelta(days=1)).strftime("%Y-%m")
    return {
        "kind": "products", "tz": "UTC", "month": prev, "period": prev, "from_period": prev,
        "to_period": prev, "account": "411", "auxiliary": "COMPTOIR", "q": "SCAN",
        "search": "scan", "category": "sale", "action": "sale.create", "entity_type": "sale",
        "type": "session_open", "status": "open",
        "from": f"{today.replace(month=1, day=1)}T00:00:00Z",
        "to": f"{today + timedelta(days=1)}T00:00:00Z",
        "updated_since": f"{today.replace(month=1, day=1)}T00:00:00Z",
    }


def param_value(spec: dict, param: dict, ids: dict, texts: dict):
    name, schema = param["name"], param.get("schema", {})
    if "$ref" in schema:
        schema = spec["components"]["schemas"][schema["$ref"].rsplit("/", 1)[-1]]
    if name in ID_PARAMS:
        return ids.get(ID_PARAMS[name])
    if "enum" in schema:
        return schema["enum"][0]
    if schema.get("type") == "boolean":
        return "false"
    if schema.get("type") == "integer":
        return {"limit": "10", "offset": "0"}.get(name, "1")
    return texts.get(name)


def probe(url: str) -> int:
    req = urllib.request.Request(url, method="GET")
    req.add_header("Authorization", "Bearer " + TOKEN)
    try:
        with urllib.request.urlopen(req) as res:
            return res.status
    except urllib.error.HTTPError as e:
        return e.code


def har_entry(url: str, query: list) -> dict:
    return {
        "startedDateTime": "2026-01-01T00:00:00.000Z", "time": 0,
        "request": {
            "method": "GET", "url": url, "httpVersion": "HTTP/1.1",
            "headers": [{"name": "Accept", "value": "application/json"}],
            "queryString": [{"name": k, "value": v} for k, v in query],
            "cookies": [], "headersSize": -1, "bodySize": 0,
        },
        "response": {
            "status": 200, "statusText": "OK", "httpVersion": "HTTP/1.1", "headers": [],
            "cookies": [], "content": {"size": 0, "mimeType": "application/json"},
            "redirectURL": "", "headersSize": -1, "bodySize": -1,
        },
        "cache": {}, "timings": {"send": 0, "wait": 0, "receive": 0},
    }


def write_har(ids: dict) -> None:
    """Écrit `scan-reads.har` : une requête GET vérifiée (2xx) par opération de lecture."""
    spec = json.loads(SPEC_FILE.read_text(encoding="utf-8"))
    texts = text_values()
    # Curseur valide de `sync/pull` : celui renvoyé par un pull réel sur le dépôt de scan.
    texts["cursor"] = call("GET", f"/depots/{ids['DEPOT']}/sync/pull")["cursor"]
    host = ENV["APP_HOST"].rstrip("/")
    entries, skipped = [], []
    for path, ops in spec["paths"].items():
        op = ops.get("get")
        if not op or path == "/api/v1/health":
            continue
        url_path, query, missing = path, [], []
        for param in op.get("parameters", []):
            value = param_value(spec, param, ids, texts)
            if value is None:
                missing.append(param["name"])
            elif param["in"] == "path":
                url_path = url_path.replace("{" + param["name"] + "}", value)
            else:
                query.append((param["name"], value))
        if missing:
            skipped.append(f"{path} (sans valeur : {', '.join(missing)})")
            continue
        # `:` laissé en clair (permis en requête) : hawk réencode `%3A` en `%253A` (400).
        url = host + url_path + ("?" + urllib.parse.urlencode(query, safe=":") if query else "")
        status = probe(url)
        if 200 <= status < 300:
            entries.append(har_entry(url, query))
        else:
            skipped.append(f"{path} -> {status}")
    har = {"log": {"version": "1.2", "creator": {"name": "seed_scan.py", "version": "1"},
                   "entries": entries}}
    HAR_FILE.write_text(json.dumps(har, ensure_ascii=False, indent=1), encoding="utf-8")
    print(f"{len(entries)} requêtes de lecture écrites dans {HAR_FILE.name}")
    for s in skipped:
        print("  ignorée :", s)


def har_only() -> None:
    """Régénère le HAR depuis les `SCAN_*_ID` existants (base déjà amorcée)."""
    global TOKEN
    TOKEN = call("POST", "/auth/login",
                 {"username": ENV["SCAN_USERNAME"], "password": ENV["SCAN_PASSWORD"]})["access_token"]
    ids = {k[5:-3]: v for k, v in ENV.items() if k.startswith("SCAN_") and k.endswith("_ID")}
    write_har(ids)


if __name__ == "__main__":
    har_only() if "--har" in sys.argv[1:] else main()
