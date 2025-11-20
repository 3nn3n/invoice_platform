use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{Mint, TokenAccount, Token, MintTo, mint_to, Transfer, Burn, burn}
};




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

    msg!("Invoice {} created for amount {} lamports", invoice_id, amount);

    let cpi_context = CpiContext::new(
        ctx.accounts.token_program.to_account_info(),
        MintTo {
            mint: ctx.accounts.mint.to_account_info(),
            to: ctx.accounts.payer_token_account.to_account_info(),
            authority: ctx.accounts.payer.to_account_info(),
        },
    );

    mint_to(cpi_context, 1)?;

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

        let cpi_accnts = Transfer {
            from: ctx.accounts.payer_token_account.to_account_info(),
            to: ctx.accounts.invoice_token_account.to_account_info(),
            authority: ctx.accounts.payer.to_account_info(),
        };

        let cpi_program = ctx.accounts.token_program.to_account_info();
        let cpi_ctx = CpiContext::new(cpi_program, cpi_accnts);

        anchor_spl::token::transfer(cpi_ctx, 1)?;

        invoice.status = InvoiceStatus::Paid; // paid

        msg!("Invoice {} paid {} lamports", invoice_id, transfer_amount);

        Ok(())
    }

    pub fn cancel_invoice(ctx: Context<CancelInvoice>, invoice_id: u64) -> Result<()> {
        let invoice = &mut ctx.accounts.invoice;
        require!(invoice.invoice_id == invoice_id, CustomError::InvalidInvoiceId);
        require!(invoice.status != InvoiceStatus::Paid, CustomError::InvoiceAlreadyPaid);
        require!(invoice.status != InvoiceStatus::Cancelled, CustomError::InvoiceAlreadyCancelled);

        let cpi_accnts = Burn {
            mint: ctx.accounts.mint.to_account_info(),
            from: ctx.accounts.invoice_token_account.to_account_info(),
            authority: ctx.accounts.payer.to_account_info(),
        };

        let cpi_program = ctx.accounts.token_program.to_account_info();
        let cpi_ctx = CpiContext::new(cpi_program, cpi_accnts);

        burn(cpi_ctx, 1)?;

        invoice.status = InvoiceStatus::Cancelled; // cancelled
        msg!("Invoice {} has been cancelled", invoice_id);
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

    #[account(mut)]
    pub mint: Account<'info, Mint>,

    #[account(mut)]
    pub invoice_token_account: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,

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

    #[account(mut)]
    pub mint: Account<'info, Mint>,

    #[account(mut)]
    pub payer_token_account: Account<'info, TokenAccount>,

    #[account(mut)]
    pub invoice_token_account: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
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

    #[account(
        init,
        payer = payer,
        seeds = [b"mint", payer.key().as_ref(), &invoice_id.to_le_bytes()],
        bump,
        mint::decimals = 0,
        mint::authority = payer,
        mint::freeze_authority = payer,
    )]
    pub mint: Account<'info, Mint>,

    #[account(
        init,
        payer = payer,
        associated_token::mint = mint,
        associated_token::authority = payer,
    )]
    pub payer_token_account: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,

}

#[account]
#[derive(InitSpace)]
pub struct Invoice {
    pub invoice_id: u64,
    pub amount: u64,
    pub payer: Pubkey,
    pub payee: Pubkey,
    pub due_date: i64,
    pub mint: Pubkey,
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