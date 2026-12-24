import { Check as CheckIcon, Plus } from 'lucide-react'
import { useState } from 'react'
import { Trash2 } from 'lucide-react'
import { useCategoriesPaged, useDeleteCategory, useSaveCategory } from '../../api/queries'
import type { Category } from '../../api/types'
import { Button, ErrorBox, Spinner } from '../../components/ui'
import { errorMessage } from '../../lib/api'

function CategoryRow({ c }: { c: Category }) {
  const save = useSaveCategory()
  const remove = useDeleteCategory()
  const [name, setName] = useState(c.name)
  const [confirming, setConfirming] = useState(false)
  const dirty = name.trim() !== '' && name.trim() !== c.name
  return (
    <li className="py-2">
      <div className="flex items-center gap-2">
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
        {!confirming && (
          <button
            type="button"
            aria-label={`Supprimer la catégorie ${c.name}`}
            onClick={() => setConfirming(true)}
            className="grid size-10 place-items-center rounded-lg text-red-700 hover:bg-red-50"
          >
            <Trash2 className="size-4" aria-hidden />
          </button>
        )}
      </div>
      {confirming && (
        <div className="mt-2 flex flex-wrap items-center gap-2 text-sm">
          <span className="text-slate-700">Supprimer « {c.name} » ? Refusé si des produits l'utilisent.</span>
          <Button loading={remove.isPending} onClick={() => remove.mutate(c.id)} className="bg-red-700 hover:bg-red-800">
            Confirmer
          </Button>
          <Button variant="secondary" onClick={() => setConfirming(false)}>
            Annuler
          </Button>
        </div>
      )}
      {save.isError && <p className="mt-1 text-xs text-red-600">{errorMessage(save.error)}</p>}
      {remove.isError && <p className="mt-1 text-xs text-red-600">{errorMessage(remove.error)}</p>}
    </li>
  )
}

export function CategoriesForm() {
  const q = useCategoriesPaged()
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
      {q.hasNextPage && (
        <Button variant="secondary" className="w-full" loading={q.isFetchingNextPage} onClick={() => q.fetchNextPage()}>
          Charger plus
        </Button>
      )}
    </div>
  )
}
