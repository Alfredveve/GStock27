import clsx from "clsx";
import { ArrowLeft, Download, Search } from "lucide-react";
import { useDeferredValue, useState } from "react";
import { Link, useSearchParams } from "react-router";
import {
  downloadCreditNote,
  downloadInvoice,
  useCreditNotes,
  useInvoices,
} from "../api/queries";
import { Button, ErrorBox, Spinner } from "../components/ui";
import { REFUND_LABEL } from "../features/sales/returns";
import { errorMessage } from "../lib/api";
import { dateTime } from "../lib/format";
import { formatMoney } from "../lib/money";
import { useAuth } from "../stores/auth";

const TABS = [
  { id: "invoices", label: "Factures" },
  { id: "credit-notes", label: "Avoirs" },
] as const;

interface Row {
  id: string;
  number: string;
  party: string;
  detail: React.ReactNode;
  amount: string;
  download: () => void;
}

function DocumentList({
  query,
  rows,
  empty,
}: {
  query: {
    isPending: boolean;
    isError: boolean;
    error: unknown;
    hasNextPage: boolean;
    isFetchingNextPage: boolean;
    fetchNextPage: () => unknown;
  };
  rows: Row[];
  empty: string;
}) {
  if (query.isPending) return <Spinner />;
  if (query.isError) return <ErrorBox message={errorMessage(query.error)} />;
  return (
    <>
      {rows.length === 0 ? (
        <p className="rounded-xl border border-slate-200 bg-white p-6 text-center text-slate-500">
          {empty}
        </p>
      ) : (
        <ul className="divide-y divide-slate-100 overflow-hidden rounded-xl border border-slate-200 bg-white">
          {rows.map((r) => (
            <li
              key={r.id}
              className="flex min-h-14 items-center gap-3 px-4 py-3"
            >
              <div className="min-w-0 flex-1">
                <p className="font-medium">{r.number}</p>
                <p className="truncate text-sm text-slate-700">{r.party}</p>
                <p className="truncate text-xs text-slate-500">{r.detail}</p>
              </div>
              <p className="font-semibold tabular-nums">{r.amount}</p>
              <Button
                variant="ghost"
                aria-label={`Télécharger ${r.number} en PDF`}
                onClick={r.download}
              >
                <Download className="size-4" aria-hidden /> PDF
              </Button>
            </li>
          ))}
        </ul>
      )}
      {query.hasNextPage && (
        <Button
          variant="secondary"
          className="w-full"
          loading={query.isFetchingNextPage}
          onClick={() => query.fetchNextPage()}
        >
          Charger plus
        </Button>
      )}
    </>
  );
}

export function InvoicesPage() {
  const depotId = useAuth((s) => s.depotId);
  const [params, setParams] = useSearchParams();
  const tab =
    params.get("tab") === "credit-notes" ? "credit-notes" : "invoices";
  const [search, setSearch] = useState("");
  const q = useDeferredValue(search.trim());
  const invoices = useInvoices(depotId, tab === "invoices" ? q : "");
  const notes = useCreditNotes(
    depotId,
    tab === "credit-notes" ? q : "",
    tab === "credit-notes",
  );

  const invoiceRows: Row[] = (
    invoices.data?.pages.flatMap((p) => p.items) ?? []
  ).map((f) => ({
    id: f.id,
    number: f.number,
    party: f.buyer.name,
    detail: (
      <>
        {dateTime(f.issued_at)} · {f.issued_by_name} ·{" "}
        <Link to={`/sales/${f.sale_id}`} className="underline">
          vente {f.sale_number}
        </Link>
      </>
    ),
    amount: formatMoney(f.total),
    download: () => downloadInvoice(f.id),
  }));
  const noteRows: Row[] = (notes.data?.pages.flatMap((p) => p.items) ?? []).map(
    (a) => ({
      id: a.id,
      number: a.number,
      party: a.buyer.name,
      detail: (
        <>
          {dateTime(a.issued_at)} · facture {a.invoice_number} ·{" "}
          <Link to={`/sales/${a.sale_id}`} className="underline">
            retour {a.return_number}
          </Link>{" "}
          · {REFUND_LABEL[a.refund_method]}
        </>
      ),
      amount: `−${formatMoney(a.total)}`,
      download: () => downloadCreditNote(a.id),
    }),
  );

  return (
    <div className="space-y-3">
      <Link
        to="/sales"
        className="inline-flex items-center gap-1 text-sm text-slate-600 hover:text-brand-700"
      >
        <ArrowLeft className="size-4" aria-hidden /> Ventes
      </Link>
      <h1 className="text-2xl font-extrabold">Factures et avoirs</h1>
      <div
        role="tablist"
        aria-label="Documents"
        className="grid grid-cols-2 rounded-lg bg-slate-200/70 p-1"
      >
        {TABS.map((t) => (
          <button
            key={t.id}
            type="button"
            role="tab"
            aria-selected={tab === t.id}
            onClick={() =>
              setParams(t.id === "invoices" ? {} : { tab: t.id }, {
                replace: true,
              })
            }
            className={clsx(
              "min-h-10 rounded-md text-sm font-medium",
              tab === t.id ? "bg-white shadow-sm" : "text-slate-600",
            )}
          >
            {t.label}
          </button>
        ))}
      </div>
      <label className="relative block">
        <Search
          className="absolute top-1/2 left-3 size-4 -translate-y-1/2 text-slate-400"
          aria-hidden
        />
        <input
          type="search"
          value={search}
          onChange={(e) => setSearch(e.target.value)}
          placeholder={
            tab === "invoices"
              ? "Numéro de facture ou de vente"
              : "Numéro d'avoir, de facture ou de retour"
          }
          aria-label={
            tab === "invoices"
              ? "Rechercher une facture"
              : "Rechercher un avoir"
          }
          className="min-h-11 w-full rounded-lg border border-slate-300 bg-white pr-3 pl-9 outline-brand-500"
        />
      </label>
      {tab === "invoices" ? (
        <DocumentList
          query={invoices}
          rows={invoiceRows}
          empty="Aucune facture."
        />
      ) : (
        <DocumentList query={notes} rows={noteRows} empty="Aucun avoir." />
      )}
    </div>
  );
}
