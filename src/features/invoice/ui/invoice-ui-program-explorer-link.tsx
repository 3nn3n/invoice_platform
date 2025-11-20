import { INVOICE_PROGRAM_ADDRESS } from '@project/anchor'
import { AppExplorerLink } from '@/components/app-explorer-link'
import { ellipsify } from '@wallet-ui/react'

export function InvoiceUiProgramExplorerLink() {
  return <AppExplorerLink address={INVOICE_PROGRAM_ADDRESS} label={ellipsify(INVOICE_PROGRAM_ADDRESS)} />
}
