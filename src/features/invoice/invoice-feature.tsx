import { useSolana } from '@/components/solana/use-solana'
import { WalletDropdown } from '@/components/wallet-dropdown'
import { AppHero } from '@/components/app-hero'
import { InvoiceUiProgramExplorerLink } from './ui/invoice-ui-program-explorer-link'
import { InvoiceUiCreate } from './ui/invoice-ui-create'
import { InvoiceUiProgram } from '@/features/invoice/ui/invoice-ui-program'

export default function InvoiceFeature() {
  const { account } = useSolana()

  if (!account) {
    return (
      <div className="max-w-4xl mx-auto">
        <div className="hero py-[64px]">
          <div className="hero-content text-center">
            <WalletDropdown />
          </div>
        </div>
      </div>
    )
  }

  return (
    <div>
      <AppHero title="Invoice" subtitle={'Run the program by clicking the "Run program" button.'}>
        <p className="mb-6">
          <InvoiceUiProgramExplorerLink />
        </p>
        <InvoiceUiCreate account={account} />
      </AppHero>
      <InvoiceUiProgram />
    </div>
  )
}
