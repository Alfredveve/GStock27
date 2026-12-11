import { type FormEvent, useState } from 'react'
import { Button, ErrorBox } from '../../components/ui'
import { applyCashierDevice } from '../../stores/auth'
import { getDevice, isValidCashierLabel } from './device'

/**
 * Réglage local de l'appareil (Admin/Superuser connecté sur le poste) : un poste de caisse
 * garde la session à la fermeture du navigateur et préfixe ses tickets hors ligne.
 */
export function CashierDeviceForm() {
  const [device, setDevice] = useState(getDevice)
  const [label, setLabel] = useState(device.label ?? '')
  const [error, setError] = useState<string | null>(null)

  const save = (e: FormEvent) => {
    e.preventDefault()
    const value = label.trim().toUpperCase()
    if (!isValidCashierLabel(value)) {
      setError('Libellé : 1 à 12 caractères (lettres, chiffres ou tiret), ex. CAISSE2.')
      return
    }
    setError(null)
    applyCashierDevice(value)
    setDevice(getDevice())
  }
  const remove = () => {
    applyCashierDevice(null)
    setDevice(getDevice())
    setLabel('')
  }

  return (
    <form onSubmit={save} className="space-y-3">
      <p className="text-sm text-slate-600">
        {device.isCashier
          ? `Cet appareil est le poste de caisse ${device.label} : la session reste ouverte après fermeture du navigateur (8 h maximum). Terminez par « Fin de service ».`
          : "Cet appareil n'est pas un poste de caisse : la session se ferme avec l'onglet."}
      </p>
      {error && <ErrorBox message={error} />}
      <label className="block space-y-1">
        <span className="text-sm font-medium">Libellé du poste</span>
        <input
          value={label}
          onChange={(e) => setLabel(e.target.value)}
          placeholder="CAISSE1"
          maxLength={12}
          className="min-h-10 w-full rounded-lg border border-slate-300 px-3 uppercase outline-brand-500"
        />
      </label>
      <div className="flex flex-wrap gap-2">
        <Button type="submit">{device.isCashier ? 'Renommer le poste' : 'Déclarer ce poste de caisse'}</Button>
        {device.isCashier && (
          <Button variant="secondary" onClick={remove}>
            Retirer le poste de caisse
          </Button>
        )}
      </div>
    </form>
  )
}
