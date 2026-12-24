import { DataTable } from '../components/DataTable'
import { DateRange } from '../components/DateRange'
import { type DateRangeValue, NO_RANGE, rangeBounds } from '../lib/dateRange';
import { ArrowLeft, Download, Search } from "lucide-react";
import { useDeferredValue, useState } from "react";
import { Link, useSearchParams } from "react-router";
import {
  downloadCreditNote,
  downloadInvoice,
  useCreditNotes,
  useInvoices,
} from "../api/queries";
import { Button, ErrorBox, Spinner, Tabs } from "../components/ui";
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
        <DataTable
          label="Documents"
          rows={rows}
          rowKey={(r) => r.id}
          columns={[
            { key: 'number', header: "Numéro", primary: true, cell: (r) => <span className="font-medium">{r.number}</span> },
            { key: 'party', header: "Client", cell: (r) => r.party },
            { key: 'detail', header: "Détail", hideOnMobile: true, cell: (r) => <span className="text-slate-600">{r.detail}</span> },
            { key: 'amount', header: "Montant", align: 'right', cell: (r) => <span className="font-semibold">{r.amount}</span> },
            {
              key: 'pdf',
              header: "PDF",
              align: 'center',
              cell: (r) => (
                <Button variant="ghost" aria-label={`Télécharger ${r.number} en PDF`} onClick={r.download}>
                  <Download className="size-4" aria-hidden /> PDF
                </Button>
              ),
            },
          ]}
        />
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
  const [dates, setDates] = useState<DateRangeValue>(NO_RANGE);
  const bounds = rangeBounds(dates);
  const invoices = useInvoices(depotId, tab === "invoices" ? q : "", bounds);
  const notes = useCreditNotes(
    depotId,
    tab === "credit-notes" ? q : "",
    tab === "credit-notes",
    bounds,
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
      <Tabs
        label="Documents"
        items={TABS}
        value={tab}
        onChange={(id) => setParams(id === "invoices" ? {} : { tab: id }, { replace: true })}
      />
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
      <DateRange value={dates} onChange={setDates} />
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
