// Here we export some useful types and functions for interacting with the Anchor program.
import InvoiceIDL from '../target/idl/invoice.json'

// Re-export the generated IDL and type
export { InvoiceIDL }

export * from './client/js'
