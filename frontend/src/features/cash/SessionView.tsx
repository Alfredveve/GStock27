import { ArrowDownToLine, ArrowUpFromLine, Lock, Printer } from 'lucide-react'
import { useState } from 'react'
import { useNavigate } from 'react-router'
import type { CashSession } from '../../api/types'
import { useCashMovements } from '../../api/queries'
import { Sheet } from '../../components/Sheet'
import { Button, Card } from '../../components/ui'
import { dateTime } from '../../lib/format'
import { formatInt, formatMoney } from '../../lib/money'
import { CloseForm } from './CloseForm'
import { DifferenceBadge } from './DifferenceBadge'
import { MovementForm } from './MovementForm'
import { MOVEMENT_LABEL, orderTotals } from './summary'
import { pendingBlockReason } from '../offline/guards'
import { useOffline } from '../offline/useOffline'
import clsx from 'clsx'
import { DataTable } from '../../components/DataTable'

type Action = 'cash_in' | 'cash_out' | 'close' | null

export function SessionView({ session, owner }: { session: CashSession; owner?: string }) {
  const [action, setAction] = useState<Action>(null)
  const closeBlocked = pendingBlockReason(useOffline().pending)
  const navigate = useNavigate()
  const open = session.status === 'open'
  const rows = orderTotals(session.totals)
  const movementCount = session.totals.reduce((n, t) => n + t.count, 0)
  const journal = useCashMovements(session.id)
  const movements = journal.data?.pages.flatMap((p) => p.items) ?? []

  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-start justify-between gap-2">
        <div>
          <h1 className="text-2xl font-extrabold">
            {open ? 'Caisse ouverte' : 'Rapport de clôture'}
            {owner && <span className="font-normal text-slate-500"> · {owner}</span>}
          </h1>
          <p className="text-sm text-slate-500">Ouverte le {dateTime(session.opened_at)}</p>
          {session.closed_at && (
            <p className="text-sm text-slate-500">Clôturée le {dateTime(session.closed_at)}</p>
          )}
        </div>
        {open ? (
          <div className="flex flex-wrap gap-2 print:hidden">
            <Button variant="secondary" onClick={() => setAction('cash_in')}>
              <ArrowDownToLine className="size-4" aria-hidden /> Apport
            </Button>
            <Button variant="secondary" onClick={() => setAction('cash_out')}>
              <ArrowUpFromLine className="size-4" aria-hidden /> Retrait
            </Button>
            <Button onClick={() => setAction('close')} disabled={closeBlocked !== null} title={closeBlocked ?? undefined}>
              <Lock className="size-4" aria-hidden /> Clôturer
            </Button>
            {closeBlocked && <p className="w-full text-sm text-amber-700">{closeBlocked} : clôture impossible.</p>}
          </div>
        ) : (
          <Button variant="secondary" onClick={() => window.print()} className="print:hidden">
            <Printer className="size-4" aria-hidden /> Imprimer
          </Button>
        )}
      </div>

      <div className="grid gap-3 sm:grid-cols-3">
        {open ? (
          <Card className="sm:col-span-3">
            <p className="text-[0.8125rem] font-semibold text-slate-500">Espèces attendues</p>
            <p className="mt-1 text-xl font-semibold tabular-nums">{formatMoney(session.current_cash)}</p>
          </Card>
        ) : (
          <>
            <Card>
              <p className="text-[0.8125rem] font-semibold text-slate-500">Attendu</p>
              <p className="mt-1 text-lg font-semibold tabular-nums">{formatMoney(session.expected_cash)}</p>
            </Card>
            <Card>
              <p className="text-[0.8125rem] font-semibold text-slate-500">Compté</p>
              <p className="mt-1 text-lg font-semibold tabular-nums">{formatMoney(session.counted_cash)}</p>
            </Card>
            <Card>
              <p className="text-[0.8125rem] font-semibold text-slate-500">Écart</p>
              <p className="mt-2">{session.difference !== null && <DifferenceBadge difference={session.difference} />}</p>
              {session.closing_note && <p className="mt-2 text-sm text-slate-600">{session.closing_note}</p>}
            </Card>
          </>
        )}
      </div>

      <Card title="Synthèse des mouvements">
        <div className="table-frame">
          <table className="w-full text-sm">
            <thead className="text-left text-xs text-slate-500">
              <tr>
                <th className="py-2 font-medium">Type</th>
                <th className="py-2 text-right font-medium">Nombre</th>
                <th className="py-2 text-right font-medium">Montant</th>
              </tr>
            </thead>
            <tbody>
              {rows.map((r) => (
                <tr key={r.type}>
                  <td className="py-2">{MOVEMENT_LABEL[r.type]}</td>
                  <td className="py-2 text-right tabular-nums">{formatInt(r.count)}</td>
                  <td className="py-2 text-right tabular-nums">{formatMoney(r.total)}</td>
                </tr>
              ))}
            </tbody>
            <tfoot>
              <tr className="bg-slate-50 font-semibold">
                <td className="py-2">{open ? 'Espèces attendues' : 'Attendu à la clôture'}</td>
                <td />
                <td className="py-2 text-right tabular-nums">
                  {formatMoney(open ? session.current_cash : session.expected_cash)}
                </td>
              </tr>
            </tfoot>
          </table>
        </div>
      </Card>

      <Card title={`Journal (${movementCount})`}>
        <DataTable
          bare
          label="Journal de caisse"
          rows={movements}
          rowKey={(m) => String(m.id)}
          columns={[
            {
              key: 'date',
              header: 'Date',
              cell: (m) => <span className="whitespace-nowrap tabular-nums">{dateTime(m.created_at)}</span>,
            },
            { key: 'type', header: 'Opération', primary: true, cell: (m) => MOVEMENT_LABEL[m.movement_type] },
            {
              key: 'reason',
              header: 'Motif',
              hideOnMobile: true,
              cell: (m) => <span className="text-slate-600">{m.reason ?? ''}</span>,
            },
            {
              key: 'amount',
              header: 'Montant',
              align: 'right',
              cell: (m) => (
                <span className={clsx('font-medium', m.amount.startsWith('-') && 'text-red-700')}>
                  {formatMoney(m.amount)}
                </span>
              ),
            },
          ]}
        />
        {journal.hasNextPage && (
          <Button variant="secondary" className="mt-3 w-full" loading={journal.isFetchingNextPage} onClick={() => journal.fetchNextPage()}>
            Charger plus
          </Button>
        )}
      </Card>

      <Sheet open={action === 'cash_in'} onOpenChange={() => setAction(null)} title="Apport d’espèces">
        <MovementForm session={session} kind="cash_in" onDone={() => setAction(null)} />
      </Sheet>
      <Sheet open={action === 'cash_out'} onOpenChange={() => setAction(null)} title="Retrait d’espèces">
        <MovementForm session={session} kind="cash_out" onDone={() => setAction(null)} />
      </Sheet>
      <Sheet open={action === 'close'} onOpenChange={() => setAction(null)} title="Clôture de caisse">
        <CloseForm
          session={session}
          onDone={(closed) => {
            setAction(null)
            // Rapport de clôture consultable et imprimable juste après.
            navigate(`/cash/${closed.id}`, { replace: true })
          }}
        />
      </Sheet>
    </div>
  )
}
