import { Check as CheckIcon, Plus } from 'lucide-react'
import { useState } from 'react'
import { useCategories, useSaveCategory } from '../../api/queries'
import type { Category } from '../../api/types'
import { Button, ErrorBox, Spinner } from '../../components/ui'
import { errorMessage } from '../../lib/api'

function CategoryRow({ c }: { c: Category }) {
  const save = useSaveCategory()
  const [name, setName] = useState(c.name)
  const dirty = name.trim() !== '' && name.trim() !== c.name
  return (
    <li className="flex items-center gap-2 py-2">
      <input
        aria-label={`Nom de la catégorie ${c.name}`}
        value={name}
        onChange={(e) => setName(e.target.value)}
        className="min-h-10 min-w-0 flex-1 rounded-lg border border-slate-300 px-3 outline-brand-500"
      />
      {dirty && (
        <button
          type="button"
          aria-label="Enregistrer le nom"
          onClick={() => save.mutate({ id: c.id, name: name.trim() })}
          className="grid size-10 place-items-center rounded-lg bg-brand-600 text-white"
        >
          <CheckIcon className="size-4" aria-hidden />
        </button>
      )}
      <label className="flex items-center gap-1 text-xs text-slate-600">
        <input
          type="checkbox"
          checked={c.is_active}
          onChange={(e) => save.mutate({ id: c.id, is_active: e.target.checked })}
          className="size-5 accent-brand-600"
        />
        Active
      </label>
      {save.isError && <span className="text-xs text-red-600">{errorMessage(save.error)}</span>}
    </li>
  )
}

export function CategoriesForm() {
  const q = useCategories()
  const create = useSaveCategory()
  const [name, setName] = useState('')
  return (
    <div className="space-y-3">
      <form
        className="flex gap-2"
        onSubmit={(e) => {
          e.preventDefault()
          if (!name.trim()) return
          create.mutate({ name: name.trim() }, { onSuccess: () => setName('') })
        }}
      >
        <input
          aria-label="Nouvelle catégorie"
          placeholder="Nouvelle catégorie"
          value={name}
          onChange={(e) => setName(e.target.value)}
          className="min-h-11 min-w-0 flex-1 rounded-lg border border-slate-300 px-3 outline-brand-500"
        />
        <Button type="submit" loading={create.isPending} disabled={!name.trim()}>
          <Plus className="size-4" aria-hidden /> Ajouter
        </Button>
      </form>
      {create.isError && <ErrorBox message={errorMessage(create.error)} />}
      {q.isPending ? (
        <Spinner />
      ) : q.isError ? (
        <ErrorBox message={errorMessage(q.error)} />
      ) : q.data.length === 0 ? (
        <p className="text-sm text-slate-500">Aucune catégorie.</p>
      ) : (
        <ul className="divide-y divide-slate-100">
          {q.data.map((c) => (
            <CategoryRow key={c.id} c={c} />
          ))}
        </ul>
      )}
    </div>
  )
}
