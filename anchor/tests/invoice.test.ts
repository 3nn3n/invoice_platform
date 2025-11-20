import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import {Invoice}  from "../target/types/invoice";
import { describe, it, expect, vi } from "vitest";

vi.setConfig({ testTimeout: 60000 });



describe("invoice", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);
  const wallet = provider.wallet as anchor.Wallet;

  const program = anchor.workspace.Invoice as Program<Invoice>;

  it("create invoice", async () => {
    const createInvoiceIx = await program.methods
      .createInvoice(
        new anchor.BN(18), // invoiceId
        new anchor.BN(10000), // amount
        wallet.publicKey, // payee
        new anchor.BN(Date.now() + 7 * 24 * 60 * 60 * 1000) // dueDate
      ).instruction();

      const blockhashContext = await provider.connection.getLatestBlockhash();

      const transaction = new anchor.web3.Transaction({
        feePayer: provider.wallet.publicKey,
        blockhash: blockhashContext.blockhash,
        lastValidBlockHeight: blockhashContext.lastValidBlockHeight,
      })
      .add(createInvoiceIx);

      console.log("Transaction: ", transaction);
      console.log("Wallet Payer: ", wallet.payer.publicKey.toBase58());
      const signature = await anchor.web3.sendAndConfirmTransaction(
        provider.connection,
        transaction,
        [wallet.payer],
      );
      console.log("Signature:", signature);

      for (let i = 1; i <= 18; i++) {

      const [invoicePda] = await anchor.web3.PublicKey.findProgramAddress(
        [
          Buffer.from("invoice"),
          wallet.publicKey.toBuffer(),
          new anchor.BN(i).toArrayLike(Buffer, "le", 8),
        ],
        program.programId
      );

      const invoiceAccount = await program.account.invoice.fetch(invoicePda);
      console.log("Invoice Account: ", invoiceAccount);

      expect(invoiceAccount.invoiceId.toNumber()).to.equal(i);
    }
  });

  it("pay invoice", async () => {
    const invoiceIdToPay = 17;

    const payInvoiceIx = await program.methods
      .payInvoice(
        new anchor.BN(invoiceIdToPay)
      ).accounts({
        payer: wallet.publicKey,
        payee: wallet.publicKey,
      })
      .instruction();

      const blockhashContext = await provider.connection.getLatestBlockhash();
      
      const transaction = new anchor.web3.Transaction({
        feePayer: provider.wallet.publicKey,
        blockhash: blockhashContext.blockhash,
        lastValidBlockHeight: blockhashContext.lastValidBlockHeight,
      })
      .add(payInvoiceIx);

      const signature = await anchor.web3.sendAndConfirmTransaction(
        provider.connection,
        transaction,
        [wallet.payer],
      );
      console.log("Signature of transaction:", signature);

      for (let i = 1; i <= 18; i++) {

      const [invoicePda] = await anchor.web3.PublicKey.findProgramAddress(
        [
          Buffer.from("invoice"),
          wallet.publicKey.toBuffer(),
          new anchor.BN(i).toArrayLike(Buffer, "le", 8),
        ],
        program.programId
      );

      const invoiceAccount = await program.account.invoice.fetch(invoicePda);
      console.log("Invoice Account: ", invoiceAccount);
    }
  });

  it("cancel invoice", async () => {
    const invoiceIdToCancel = 12;

    const cancelInvoiceIx = await program.methods
      .cancelInvoice(
        new anchor.BN(invoiceIdToCancel)
      ).instruction();

      const blockhashContext = await provider.connection.getLatestBlockhash();
      
      const transaction = new anchor.web3.Transaction({
        feePayer: provider.wallet.publicKey,
        blockhash: blockhashContext.blockhash,
        lastValidBlockHeight: blockhashContext.lastValidBlockHeight,
      })
      .add(cancelInvoiceIx);

      const signature = await anchor.web3.sendAndConfirmTransaction(
        provider.connection,
        transaction,
        [wallet.payer],
      );
      console.log("Signature of transaction:", signature);

      for (let i = 1; i <= 14; i++) {

      const [invoicePda] = await anchor.web3.PublicKey.findProgramAddress(
        [
          Buffer.from("invoice"),
          wallet.publicKey.toBuffer(),
          new anchor.BN(i).toArrayLike(Buffer, "le", 8),
        ],
        program.programId
      );

      const invoiceAccount = await program.account.invoice.fetch(invoicePda);
      console.log("Invoice Account: ", invoiceAccount);
    }

  });
});


