use anchor_lang::{
    prelude::*,
    system_program::{self, Transfer},
};

declare_id!("29QYru96u1Sio9XCeppHL1yfotfFvfQfg1s33nWYiSjK");

pub const MAX_TEXT_LEN: usize = 140;

#[program]
pub mod pda_message_board {
    use super::*;

    pub fn create_message(
        ctx: Context<CreateMessage>,
        message_id: u64,
        text: String,
    ) -> Result<()> {
        validate_text(&text)?;
        ctx.accounts.message.set_inner(Message {
            author: ctx.accounts.author.key(),
            message_id,
            text,
            tips: 0,
            bump: ctx.bumps.message,
        });
        Ok(())
    }

    pub fn edit_message(ctx: Context<EditMessage>, text: String) -> Result<()> {
        validate_text(&text)?;
        ctx.accounts.message.text = text;
        Ok(())
    }

    pub fn tip(ctx: Context<Tip>, amount: u64) -> Result<()> {
        require!(amount > 0, BoardError::ZeroTip);
        require_keys_eq!(
            ctx.accounts.message.author,
            ctx.accounts.recipient.key(),
            BoardError::WrongRecipient
        );
        system_program::transfer(
            CpiContext::new(
                ctx.accounts.system_program.key(),
                Transfer {
                    from: ctx.accounts.tipper.to_account_info(),
                    to: ctx.accounts.recipient.to_account_info(),
                },
            ),
            amount,
        )?;
        let message = &mut ctx.accounts.message;
        message.tips = message
            .tips
            .checked_add(amount)
            .ok_or(BoardError::Overflow)?;
        Ok(())
    }

    pub fn close_message(_ctx: Context<CloseMessage>) -> Result<()> {
        Ok(())
    }
}

fn validate_text(text: &str) -> Result<()> {
    require!(
        !text.trim().is_empty() && text.len() <= MAX_TEXT_LEN,
        BoardError::InvalidText
    );
    Ok(())
}

#[derive(Accounts)]
#[instruction(message_id: u64)]
pub struct CreateMessage<'info> {
    #[account(mut)]
    pub author: Signer<'info>,
    #[account(
        init,
        payer = author,
        space = Message::SPACE,
        seeds = [b"message", author.key().as_ref(), &message_id.to_le_bytes()],
        bump
    )]
    pub message: Account<'info, Message>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct EditMessage<'info> {
    #[account(
        mut,
        seeds = [b"message", author.key().as_ref(), &message.message_id.to_le_bytes()],
        bump = message.bump,
        has_one = author
    )]
    pub message: Account<'info, Message>,
    pub author: Signer<'info>,
}

#[derive(Accounts)]
pub struct Tip<'info> {
    #[account(mut)]
    pub message: Account<'info, Message>,
    #[account(mut)]
    pub tipper: Signer<'info>,
    /// CHECK: recipient is compared with message.author and only receives lamports.
    #[account(mut)]
    pub recipient: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct CloseMessage<'info> {
    #[account(
        mut,
        seeds = [b"message", author.key().as_ref(), &message.message_id.to_le_bytes()],
        bump = message.bump,
        has_one = author,
        close = author
    )]
    pub message: Account<'info, Message>,
    #[account(mut)]
    pub author: Signer<'info>,
}

#[account]
pub struct Message {
    pub author: Pubkey,
    pub message_id: u64,
    pub text: String,
    pub tips: u64,
    pub bump: u8,
}

impl Message {
    pub const SPACE: usize = 8 + 32 + 8 + 4 + MAX_TEXT_LEN + 8 + 1;
}

#[error_code]
pub enum BoardError {
    #[msg("Text must contain 1 to 140 UTF-8 bytes")]
    InvalidText,
    #[msg("The recipient must be the message author")]
    WrongRecipient,
    #[msg("The tip must be greater than zero")]
    ZeroTip,
    #[msg("The total tips counter overflowed")]
    Overflow,
}
