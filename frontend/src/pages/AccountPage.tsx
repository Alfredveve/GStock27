import { Card } from '../components/ui'
import { ROLE_LABEL } from '../features/admin/admin'
import { PasswordForm } from '../features/account/PasswordForm'
import { MyCommissions } from '../features/commissions/MyCommissions'
import { CashierDeviceForm } from '../features/offline/CashierDeviceForm'
import { isManager, useAuth } from '../stores/auth'

export function AccountPage() {
  const user = useAuth((s) => s.user)
  if (!user) return null
  return (
    <div className="space-y-3">
      <h1 className="text-2xl font-extrabold">Mon compte</h1>
      <Card>
        <p className="font-medium">{user.full_name}</p>
        <p className="text-sm text-slate-500">
          {user.username} · {ROLE_LABEL[user.role]}
        </p>
      </Card>
      <Card title="Mes commissions">
        <MyCommissions />
      </Card>
      {isManager(user) && (
        <Card title="Poste de caisse (cet appareil)">
          <CashierDeviceForm />
        </Card>
      )}
      <Card title="Changer mon mot de passe">
        <PasswordForm />
      </Card>
    </div>
  )
}
