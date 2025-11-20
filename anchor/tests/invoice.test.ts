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
        new anchor.BN(12), // invoiceId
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


      const [invoicePda] = await anchor.web3.PublicKey.findProgramAddress(
        [
          Buffer.from("invoice"),
          wallet.publicKey.toBuffer(),
          new anchor.BN(3).toArrayLike(Buffer, "le", 8),
        ],
        program.programId
      );

      const invoiceAccount = await program.account.invoice.fetch(invoicePda);
      console.log("Invoice Account: ", invoiceAccount);
      console.log("Mint", invoiceAccount.mint.toBase58());

      expect(invoiceAccount.invoiceId.toNumber()).toBe(3);

  });

  it("pay invoice", async () => {
    const payId = 3;

    const [invoicePda] = await anchor.web3.PublicKey.findProgramAddress(
      [
        Buffer.from("invoice"),
        wallet.publicKey.toBuffer(),
        new anchor.BN(payId).toArrayLike(Buffer, "le", 8),
      ],
      program.programId
    );

  
    const invoiceAccount = await program.account.invoice.fetch(invoicePda);
    const mintAddress = invoiceAccount.mint;

   
    const [mintPda] = await anchor.web3.PublicKey.findProgramAddress(
      [
        Buffer.from("mint"),
        wallet.publicKey.toBuffer(),
        new anchor.BN(payId).toArrayLike(Buffer, "le", 8),
      ],
      program.programId
    );

   
    const payerTokenAccount = await anchor.utils.token.associatedAddress({
      mint: mintPda,
      owner: wallet.publicKey,
    });

    const invoiceTokenAccount = await anchor.utils.token.associatedAddress({
      mint: mintPda,
      owner: invoiceAccount.payee,
    });

    const payInvoiceIx = await program.methods
      .payInvoice(new anchor.BN(payId))
      .accounts({
        payer: wallet.publicKey,
        payee: invoiceAccount.payee,
        mint: mintPda,
        payerTokenAccount: payerTokenAccount,
        invoiceTokenAccount: invoiceTokenAccount,
      })
      .instruction();
  
      const blockhashContext = await provider.connection.getLatestBlockhash();

      const transaction = new anchor.web3.Transaction({
        feePayer: provider.wallet.publicKey,
        blockhash: blockhashContext.blockhash,
        lastValidBlockHeight: blockhashContext.lastValidBlockHeight,
      })
      .add(payInvoiceIx);

      console.log("Transaction: ", transaction);
      console.log("Wallet Payer: ", wallet.payer.publicKey.toBase58());
      const signature = await anchor.web3.sendAndConfirmTransaction(
        provider.connection,
        transaction,
        [wallet.payer],
      );
      console.log("Signature:", signature);

      const updatedInvoiceAccount = await program.account.invoice.fetch(invoicePda);
      console.log("Invoice Account After Payment: ", updatedInvoiceAccount);

      expect(updatedInvoiceAccount.status).toHaveProperty("paid"); 
  });

  it("cancel invoice", async () => {
    const cancelId = 4; 


    const [invoicePda] = await anchor.web3.PublicKey.findProgramAddress(
      [
        Buffer.from("invoice"),
        wallet.publicKey.toBuffer(),
        new anchor.BN(cancelId).toArrayLike(Buffer, "le", 8),
      ],
      program.programId
    );

    const invoiceAccount = await program.account.invoice.fetch(invoicePda);

    const [mintPda] = await anchor.web3.PublicKey.findProgramAddress(
      [
        Buffer.from("mint"),
        wallet.publicKey.toBuffer(),
        new anchor.BN(cancelId).toArrayLike(Buffer, "le", 8),
      ],
      program.programId
    );

    const invoiceTokenAccount = await anchor.utils.token.associatedAddress({
      mint: mintPda,
      owner: invoiceAccount.payee,
    });



    const cancelInvoiceIx = await program.methods
      .cancelInvoice(new anchor.BN(cancelId))
      .accounts({
        payer: wallet.publicKey,
        mint: mintPda,
        invoiceTokenAccount: invoiceTokenAccount,
      })
      .instruction();
  
      const blockhashContext = await provider.connection.getLatestBlockhash();

      const transaction = new anchor.web3.Transaction({
        feePayer: provider.wallet.publicKey,
        blockhash: blockhashContext.blockhash,
        lastValidBlockHeight: blockhashContext.lastValidBlockHeight,
      })
      .add(cancelInvoiceIx);

      console.log("Transaction: ", transaction);
      console.log("Wallet Payer: ", wallet.payer.publicKey.toBase58());
      const signature = await anchor.web3.sendAndConfirmTransaction(
        provider.connection,
        transaction,
        [wallet.payer],
      );
      console.log("Signature:", signature);

      const updatedInvoiceAccount = await program.account.invoice.fetch(invoicePda);
      console.log("Invoice Account After Cancellation: ", updatedInvoiceAccount);

      expect(updatedInvoiceAccount.status).toHaveProperty("cancelled"); 
  });


});


