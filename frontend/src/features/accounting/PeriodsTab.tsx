import clsx from 'clsx'
import { TriangleAlert } from 'lucide-react'
import { useState } from 'react'
import { useAccountingChecks, useAccountingPeriods, useClosePeriodMutation } from '../../api/queries'
import { Button, Card, ErrorBox, Spinner } from '../../components/ui'
import { errorMessage } from '../../lib/api'
import { dateTime } from '../../lib/format'
import { formatMoney } from '../../lib/money'
import { closablePeriod, periodLabel } from './accounting'
import { EntryList } from './EntryList'

function Checks({ period }: { period: string }) {
  const q = useAccountingChecks(period)
  if (q.isPending) return <Spinner />
  if (q.isError) return <ErrorBox message={errorMessage(q.error)} />
  const { cash_surpluses, suspense_entries, offline_shortages, party_mismatches } = q.data
  // Absent des anciennes réponses : traité comme soldé.
  const opening = q.data.opening_balance ?? '0'
  const openingOpen = !/^-?0*(\.0*)?$/.test(opening)
  const none =
    cash_surpluses.length + suspense_entries.length + offline_shortages.length + party_mismatches.length === 0 &&
    !openingOpen
  return (
    <Card title={`Points à vérifier — ${periodLabel(period)}`}>
      {none ? (
        <p className="text-sm text-slate-500">Rien à signaler.</p>
      ) : (
        <div className="space-y-4 text-sm">
          {cash_surpluses.length > 0 && (
            <section>
              <h3 className="mb-1 font-semibold">Excédents de caisse (non comptabilisés)</h3>
              <ul className="space-y-1">
                {cash_surpluses.map((s) => (
                  <li key={s.cash_session_id} className="flex justify-between gap-3">
                    <span>
                      {s.depot_code} · {s.user_name} · {dateTime(s.closed_at)}
                      {s.closing_note && <span className="text-slate-500"> · {s.closing_note}</span>}
                    </span>
                    <span className="tabular-nums">{formatMoney(s.difference)}</span>
                  </li>
                ))}
              </ul>
            </section>
          )}
          {openingOpen && (
            <section>
              <h3 className="mb-1 font-semibold">Reprise des soldes d'ouverture à solder</h3>
              <p className="text-slate-600">
                Solde du compte de reprise (débit − crédit) : <span className="tabular-nums">{formatMoney(opening)}</span>. À
                virer sur les comptes de capitaux par une écriture du comptable.
              </p>
            </section>
          )}
          {offline_shortages.length > 0 && (
            <section>
              <h3 className="mb-1 font-semibold">Ventes hors ligne en stock négatif</h3>
              <ul className="space-y-1">
                {offline_shortages.map((s) => (
                  <li key={`${s.sale_id}-${s.product_name}`}>
                    {s.sale_number}
                    {s.offline_ref && ` (${s.offline_ref})`} · {s.product_name} : manque {s.shortage_base}
                  </li>
                ))}
              </ul>
            </section>
          )}
          {party_mismatches.length > 0 && (
            <section>
              <h3 className="mb-1 font-semibold">Tiers en écart avec la comptabilité (à ce jour)</h3>
              <p className="mb-1 text-xs text-slate-500">
                Souvent un code client ou fournisseur modifié après une clôture : l'ancien code garde son solde comptable.
              </p>
              <ul className="space-y-1">
                {party_mismatches.map((m) => (
                  <li key={`${m.kind}-${m.code}`} className="flex justify-between gap-3">
                    <span>
                      {m.kind === 'customer' ? 'Client' : 'Fournisseur'} {m.code}
                      {m.name ? ` · ${m.name}` : ' · aucun tiers ne porte ce code'}
                    </span>
                    <span className="text-right tabular-nums">
                      compta {formatMoney(m.accounting_balance)} · solde {formatMoney(m.operational_balance)}
                    </span>
                  </li>
                ))}
              </ul>
            </section>
          )}
          {suspense_entries.length > 0 && (
            <section>
              <h3 className="mb-1 font-semibold">Écritures au compte d'attente</h3>
              <EntryList entries={suspense_entries} />
            </section>
          )}
        </div>
      )}
    </Card>
  )
}

export function PeriodsTab() {
  const periods = useAccountingPeriods()
  const close = useClosePeriodMutation()
  const [confirming, setConfirming] = useState<string | null>(null)
  const [selected, setSelected] = useState<string | null>(null)
  if (periods.isPending) return <Spinner />
  if (periods.isError) return <ErrorBox message={errorMessage(periods.error)} />
  const closable = closablePeriod(periods.data)
  const shown = selected ?? closable ?? periods.data[0]?.period ?? null
  return (
    <div className="space-y-3">
      {periods.data.length === 0 ? (
        <p className="rounded-xl border border-slate-200 bg-white p-6 text-center text-slate-500">Aucune période.</p>
      ) : (
        <ul className="divide-y divide-slate-100 overflow-hidden rounded-xl border border-slate-200 bg-white">
          {periods.data.map((p) => (
            <li key={p.period} className={clsx('px-4 py-3', shown === p.period && 'bg-brand-50/60')}>
              <div className="flex flex-wrap items-center gap-3">
                <button
                  type="button"
                  onClick={() => setSelected(p.period)}
                  className="min-w-0 flex-1 text-left"
                  aria-pressed={shown === p.period}
                >
                  <p className="font-medium capitalize">{periodLabel(p.period)}</p>
                  <p className="text-xs text-slate-500">
                    {p.status === 'closed'
                      ? `Clos le ${p.closed_at ? dateTime(p.closed_at) : '—'}${p.closed_by_name ? ` par ${p.closed_by_name}` : ''} · ${p.entry_count ?? 0} écritures`
                      : 'Ouverte'}
                  </p>
                </button>
                {p.period === closable && confirming !== p.period && (
                  <Button aria-label={`Clôturer ${periodLabel(p.period)}`} onClick={() => setConfirming(p.period)}>
                    Clôturer
                  </Button>
                )}
              </div>
              {confirming === p.period && (
                <div role="alert" className="mt-3 space-y-2 rounded-lg border border-amber-300 bg-amber-50 p-3 text-sm text-amber-900">
                  <p className="flex items-start gap-2">
                    <TriangleAlert className="mt-0.5 size-4 shrink-0" aria-hidden />
                    Définitif : les écritures seront numérotées et ne pourront plus changer.
                  </p>
                  <div className="flex flex-wrap gap-2">
                    <Button
                      loading={close.isPending}
                      onClick={() => close.mutate(p.period, { onSuccess: () => setConfirming(null) })}
                    >
                      Confirmer la clôture
                    </Button>
                    <Button variant="ghost" disabled={close.isPending} onClick={() => setConfirming(null)}>
                      Annuler
                    </Button>
                  </div>
                  {close.isError && <ErrorBox message={errorMessage(close.error)} />}
                </div>
              )}
            </li>
          ))}
        </ul>
      )}
      {shown && <Checks period={shown} />}
    </div>
  )
}
