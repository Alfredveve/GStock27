import { lazy, type ReactNode, Suspense } from 'react'
import { Navigate, createBrowserRouter } from 'react-router'
import { RouterProvider } from 'react-router/dom'
import { Layout } from './components/Layout'
import { RequireAuth } from './components/RequireAuth'
import { Spinner } from './components/ui'
import { LoginPage } from './pages/LoginPage'
import { ForgotPasswordPage } from './pages/ForgotPasswordPage'
import { RegisterPage } from './pages/RegisterPage'
import { AccountPage } from './pages/AccountPage'
import { RejectedSalesPage } from './features/offline/RejectedSales'
import { AccountingPage } from './pages/AccountingPage'
import { AdminPage } from './pages/AdminPage'
import { AuditPage } from './pages/AuditPage'
import { ImportsPage } from './pages/ImportsPage'
import { CommissionsPage } from './pages/CommissionsPage'
import { CommissionStatementPage } from './pages/CommissionStatementPage'
import { ExpensePage } from './pages/ExpensePage'
import { RelancesPage } from './pages/RelancesPage'
import { TreasuryPage } from './pages/TreasuryPage'
import { CashPage } from './pages/CashPage'
import { CashSessionPage } from './pages/CashSessionPage'
import { CatalogPage } from './pages/CatalogPage'
import { CustomerPage } from './pages/CustomerPage'
import { CustomersPage } from './pages/CustomersPage'
import { NewPurchasePage } from './pages/NewPurchasePage'
import { PurchaseDetailPage } from './pages/PurchaseDetailPage'
import { NewPurchaseOrderPage } from './pages/NewPurchaseOrderPage'
import { PurchaseOrderPage } from './pages/PurchaseOrderPage'
import { PurchasesPage } from './pages/PurchasesPage'
import { ContainersPage } from './pages/ContainersPage'
import { InventoriesPage } from './pages/InventoriesPage'
import { InventoryPage } from './pages/InventoryPage'
import { NewTransferPage } from './pages/NewTransferPage'
import { StockPage } from './pages/StockPage'
import { TransferDetailPage } from './pages/TransferDetailPage'
import { TransfersPage } from './pages/TransfersPage'
import { SupplierPage } from './pages/SupplierPage'
import { SuppliersPage } from './pages/SuppliersPage'
import { ProductPage } from './pages/ProductPage'
import { PosPage } from './pages/PosPage'
import { SaleDetailPage } from './pages/SaleDetailPage'
import { SalesPage } from './pages/SalesPage'
import { NewQuotePage } from './pages/NewQuotePage'
import { InvoicesPage } from './pages/InvoicesPage'
import { QuoteDetailPage } from './pages/QuoteDetailPage'
import { QuotesPage } from './pages/QuotesPage'
import { isAdmin, isManager, useAuth } from './stores/auth'

// Recharts n'est chargé que pour le tableau de bord (caisse mobile plus légère).
const DashboardPage = lazy(() =>
  import('./pages/DashboardPage').then((m) => ({ default: m.DashboardPage })),
)

function Home() {
  const user = useAuth((s) => s.user)
  return isManager(user) ? (
    <Suspense fallback={<Spinner />}>
      <DashboardPage />
    </Suspense>
  ) : (
    <Navigate to="/pos" replace />
  )
}

/** Écrans de gestion : Admin/Superuser (l'API refuse de toute façon les écritures). */
function ManagerOnly({ children }: { children: ReactNode }) {
  const user = useAuth((s) => s.user)
  return isManager(user) ? children : <Navigate to="/pos" replace />
}

/** Administration (utilisateurs, dépôts) : Admin uniquement. */
function AdminOnly({ children }: { children: ReactNode }) {
  const user = useAuth((s) => s.user)
  return isAdmin(user) ? children : <Navigate to="/" replace />
}

const router = createBrowserRouter([
  { path: '/login', element: <LoginPage /> },
  { path: '/register', element: <RegisterPage /> },
  { path: '/forgot-password', element: <ForgotPasswordPage /> },
  {
    element: <RequireAuth />,
    children: [
      {
        element: <Layout />,
        children: [
          { index: true, element: <Home /> },
          { path: 'pos', element: <PosPage /> },
          { path: 'cash', element: <CashPage /> },
          { path: 'cash/:id', element: <CashSessionPage /> },
          { path: 'sales', element: <SalesPage /> },
          { path: 'sales/:id', element: <SaleDetailPage /> },
          { path: 'invoices', element: <InvoicesPage /> },
          { path: 'quotes', element: <QuotesPage /> },
          { path: 'quotes/new', element: <NewQuotePage /> },
          { path: 'quotes/:id', element: <QuoteDetailPage /> },
          { path: 'customers', element: <CustomersPage /> },
          { path: 'stock', element: <StockPage /> },
          { path: 'containers', element: <ContainersPage /> },
          { path: 'inventories', element: <InventoriesPage /> },
          { path: 'inventories/:id', element: <InventoryPage /> },
          { path: 'transfers', element: <ManagerOnly><TransfersPage /></ManagerOnly> },
          { path: 'transfers/new', element: <ManagerOnly><NewTransferPage /></ManagerOnly> },
          { path: 'transfers/:id', element: <ManagerOnly><TransferDetailPage /></ManagerOnly> },
          { path: 'customers/:id', element: <CustomerPage /> },
          { path: 'purchases', element: <ManagerOnly><PurchasesPage /></ManagerOnly> },
          { path: 'purchases/new', element: <ManagerOnly><NewPurchasePage /></ManagerOnly> },
          { path: 'purchases/:id', element: <ManagerOnly><PurchaseDetailPage /></ManagerOnly> },
          { path: 'purchase-orders/new', element: <ManagerOnly><NewPurchaseOrderPage /></ManagerOnly> },
          { path: 'purchase-orders/:id', element: <ManagerOnly><PurchaseOrderPage /></ManagerOnly> },
          { path: 'suppliers', element: <ManagerOnly><SuppliersPage /></ManagerOnly> },
          { path: 'suppliers/:id', element: <ManagerOnly><SupplierPage /></ManagerOnly> },
          { path: 'catalog', element: <ManagerOnly><CatalogPage /></ManagerOnly> },
          { path: 'catalog/:id', element: <ManagerOnly><ProductPage /></ManagerOnly> },
          { path: 'account', element: <AccountPage /> },
          { path: 'offline/rejected', element: <RejectedSalesPage /> },
          { path: 'audit', element: <ManagerOnly><AuditPage /></ManagerOnly> },
          { path: 'relances', element: <ManagerOnly><RelancesPage /></ManagerOnly> },
          { path: 'treasury', element: <ManagerOnly><TreasuryPage /></ManagerOnly> },
          { path: 'expenses/:id', element: <ManagerOnly><ExpensePage /></ManagerOnly> },
          { path: 'commissions', element: <ManagerOnly><CommissionsPage /></ManagerOnly> },
          { path: 'commissions/:sellerId', element: <ManagerOnly><CommissionStatementPage /></ManagerOnly> },
          { path: 'accounting', element: <AdminOnly><AccountingPage /></AdminOnly> },
          { path: 'admin', element: <AdminOnly><AdminPage /></AdminOnly> },
          { path: 'imports', element: <AdminOnly><ImportsPage /></AdminOnly> },
          { path: '*', element: <Navigate to="/" replace /> },
        ],
      },
    ],
  },
])

export default function App() {
  return <RouterProvider router={router} />
}
