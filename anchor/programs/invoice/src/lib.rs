use anchor_lang::prelude::*;

declare_id!("3NP5K5bDEL8T2fkCczbZW8SM1CAK5pFMEF4AUBeM567d");

#[program]
pub mod invoice {
    use super::*;

    pub fn create_invoice(ctx: Context<CreateInvoice>, 
        invoice_id: u64, 
        amount: u64, 
        payee: Pubkey, 
        due_date: i64) -> Result<()> {
    let invoice_account = &mut ctx.accounts.invoice;
    invoice_account.invoice_id = invoice_id;
    invoice_account.amount = amount;
    invoice_account.payer = ctx.accounts.payer.key();
    invoice_account.payee = payee;
    invoice_account.due_date = due_date;
    invoice_account.status = InvoiceStatus::Unpaid; // pending  
    invoice_account.bump = ctx.bumps.invoice;

        Ok(())
    }

    pub fn pay_invoice(ctx: Context<PayInvoice>, invoice_id: u64) -> Result<()> {
        let invoice = &mut ctx.accounts.invoice;

        require!(invoice.invoice_id == invoice_id, CustomError::InvalidInvoiceId);
        require!(invoice.status != InvoiceStatus::Paid, CustomError::InvoiceAlreadyPaid);
        require!(invoice.status != InvoiceStatus::Cancelled, CustomError::InvoiceAlreadyCancelled);

        let transfer_amount = invoice.amount;
        let payer = &mut ctx.accounts.payer;
        let payee = &mut ctx.accounts.payee;
        let system_program = &ctx.accounts.system_program;

        let instruction = anchor_lang::solana_program::system_instruction::transfer(
            &payer.key(),
            &payee.key(),
            transfer_amount,
        );

        let account_infos = [
            payer.to_account_info(),
            payee.to_account_info(),
            system_program.to_account_info(),
        ];

        anchor_lang::solana_program::program::invoke(
            &instruction,
            &account_infos,
        )?;

        invoice.status = InvoiceStatus::Paid; // paid

        msg!("Invoice {} paid {} lamports", invoice_id, transfer_amount);

        Ok(())
    }

    pub fn cancel_invoice(ctx: Context<CancelInvoice>, invoice_id: u64) -> Result<()> {
        let invoice = &mut ctx.accounts.invoice;
        require!(invoice.invoice_id == invoice_id, CustomError::InvalidInvoiceId);
        require!(invoice.status != InvoiceStatus::Paid, CustomError::InvoiceAlreadyPaid);
        require!(invoice.status != InvoiceStatus::Cancelled, CustomError::InvoiceAlreadyCancelled);

        invoice.status = InvoiceStatus::Cancelled; // cancelled
        


        Ok(())
    }

}

#[derive(Accounts)]
#[instruction(invoice_id: u64)]
pub struct CancelInvoice<'info>{
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(
        mut,
        seeds = [b"invoice", 
        payer.key().as_ref(), 
        &invoice_id.to_le_bytes()],
        bump
    )]
    pub invoice: Account<'info, Invoice>,

    pub system_program: Program<'info, System>,

}


#[derive(Accounts)]
#[instruction(invoice_id: u64)]
pub struct PayInvoice<'info>{
    #[account(mut)]
    pub payer: Signer<'info>,

    #[account(mut)]
    pub payee: Signer<'info>,

    #[account(
        mut,
        seeds = [b"invoice", 
        payer.key().as_ref(), 
        &invoice_id.to_le_bytes()],
        bump
    )]
    pub invoice: Account<'info, Invoice>,

    pub system_program: Program<'info, System>,

}

#[derive(Accounts)]
#[instruction(invoice_id: u64)]
pub struct CreateInvoice<'info>{
    #[account(mut)]
    pub payer: Signer<'info>,

    #[account(
        init,
        payer = payer,
        space = 8 + Invoice::INIT_SPACE,
        seeds = [b"invoice", payer.key().as_ref(), &invoice_id.to_le_bytes()],
        bump,

    )]
    pub invoice: Account<'info, Invoice>,

    pub system_program: Program<'info, System>,



}

#[account]
#[derive(InitSpace)]
pub struct Invoice {
    pub invoice_id: u64,
    pub amount: u64,
    pub payer: Pubkey,
    pub payee: Pubkey,
    pub due_date: i64,
    pub status: InvoiceStatus,      // 0 = pending, 1 = paid, 2 = cancelled
    pub bump: u8,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq, InitSpace)]
pub enum InvoiceStatus {
    Unpaid,
    Paid,
    Cancelled,
}


#[error_code]
pub enum CustomError {
    #[msg("Invalid Invoice ID")]
    InvalidInvoiceId,
    #[msg("Invoice already paid")]
    InvoiceAlreadyPaid,
    #[msg("Invoice already cancelled")]
    InvoiceAlreadyCancelled,
}