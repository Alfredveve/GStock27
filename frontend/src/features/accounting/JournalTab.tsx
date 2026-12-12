import clsx from 'clsx'
import { useState } from 'react'
import { downloadJournal, useDepots, useJournal, type JournalFilter } from '../../api/queries'
import type { JournalCode } from '../../api/types'
import { ErrorBox, Spinner } from '../../components/ui'
import { errorMessage } from '../../lib/api'
import { Field, input } from '../treasury/fields'
import { currentPeriod, JOURNALS } from './accounting'
import { EntryList } from './EntryList'
import { Empty, ExportButtons, PeriodField, ProvisionalBanner } from './parts'

export function JournalTab() {
  const [filter, setFilter] = useState<JournalFilter>(() => ({ period: currentPeriod(new Date()) }))
  const depots = useDepots()
  const q = useJournal(filter)
  return (
    <div className="space-y-3">
      <div className="flex flex-wrap items-end gap-3">
        <PeriodField label="Période" value={filter.period} onChange={(period) => setFilter({ ...filter, period })} />
        <Field label="Journal">
          <select
            value={filter.journal ?? ''}
            onChange={(e) => setFilter({ ...filter, journal: (e.target.value || undefined) as JournalCode | undefined })}
            className={clsx(input, 'max-w-56')}
          >
            <option value="">Tous</option>
            {JOURNALS.map((j) => (
              <option key={j.code} value={j.code}>
                {j.code} — {j.label}
              </option>
            ))}
          </select>
        </Field>
        <Field label="Dépôt">
          <select
            value={filter.depotId ?? ''}
            onChange={(e) => setFilter({ ...filter, depotId: e.target.value || undefined })}
            className={clsx(input, 'max-w-56')}
          >
            <option value="">Tous</option>
            {depots.data?.map((d) => (
              <option key={d.id} value={d.id}>
                {d.code} — {d.name}
              </option>
            ))}
          </select>
        </Field>
      </div>
      <ExportButtons
        formats={[
          ['csv', 'CSV'],
          ['xlsx', 'Excel'],
        ]}
        onDownload={(f) => downloadJournal(filter, f)}
      />
      {q.isPending ? (
        <Spinner />
      ) : q.isError ? (
        <ErrorBox message={errorMessage(q.error)} />
      ) : (
        <>
          {q.data.provisional && <ProvisionalBanner />}
          {q.data.entries.length === 0 ? (
            <Empty>Aucune écriture pour cette période.</Empty>
          ) : (
            <>
              <p className="text-xs text-slate-500">
                {q.data.entries.length} écriture{q.data.entries.length > 1 ? 's' : ''} · Montants en {q.data.currency_label}.
              </p>
              <EntryList entries={q.data.entries} />
            </>
          )}
        </>
      )}
    </div>
  )
}
