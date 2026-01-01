use anchor_lang::prelude::*;

declare_id!("11111111111111111111111111111111");

#[program]
pub mod my_project {
    use super::*;

    pub fn create_task(ctx: Context<CreateTask>, title: String,
        description: String, task_id: u64, ) -> Result<()> {
        let task = &mut ctx.accounts.task;
        let clock = Clock::get()?;

        require!(title.len() <= 50, TaskError::TitleTooLong);
        require!(description.len() <= 200, TaskError::DescriptionTooLong);

        task.owner = ctx.accounts.user.key();
        task.title = title;
        task.description = description;
        task.is_complete = false;
        task.created_at = clock.unix_timestamp;
        task.task_id = task_id;

        Ok(())
    }

    #[derive(Accounts)]
    #[instruction(title: String, description: String, task_id: u64)]
    pub struct CreateTask<'info> {
        #[account(
        init,
        payer = user,
        space = 8 + 315,
        seeds = [b"task", user.key().as_ref(), &task_id.to_le_bytes()],
        bump
    )]
        pub task: Account<'info, Task>,

        #[account(mut)]
        pub user: Signer<'info>,

        pub system_program: Program<'info, System>,
    }

    pub fn update_task(ctx: Context<UpdateTask>, is_complete: bool) -> Result<()> {
        let task = &mut ctx.accounts.task;
        task.is_complete = is_complete;
        Ok(())
    }

    #[derive(Accounts)]
    pub struct UpdateTask<'info> {
        #[account(
        mut,
        seeds = [b"task", user.key().as_ref(), &task.task_id.to_le_bytes()],
        bump,
        has_one = owner @ TaskError::Unauthorized
    )]
        pub task: Account<'info, Task>,

        #[account(mut)]
        pub user: Signer<'info>,

        /// CHECK: This is safe because we're just checking ownership
        pub owner: AccountInfo<'info>,
    }

    pub fn delete_task(_ctx: Context<DeleteTask>) -> Result<()> {
        // The account closure is handled automatically by the `close` constraint
        Ok(())
    }

    #[derive(Accounts)]
    pub struct DeleteTask<'info> {
        #[account(
        mut,
        seeds = [b"task", user.key().as_ref(), &task.task_id.to_le_bytes()],
        bump,
        has_one = owner @ TaskError::Unauthorized,
        close = user
    )]
        pub task: Account<'info, Task>,

        #[account(mut)]
        pub user: Signer<'info>,

        /// CHECK: This is safe because we're just checking ownership
        pub owner: AccountInfo<'info>,
    }
}

// account to store a single task
#[account]
pub struct Task {
    pub owner: Pubkey,       // who created this task (32 bytes)
    pub title: String,       // task title (4 + 50 bytes max)
    pub description: String, // task description ( 4 + 200 bytes max)
    pub is_complete: bool,   // completion status ( 1 byte )
    pub created_at: i64,     // Timestamp (8 bytes)
    pub task_id: u64,        // Unique ID for this user's task (8 bytes)
}

#[error_code]
pub enum TaskError {
    #[msg("Title must be 50 characters or less")]
    TitleTooLong,

    #[msg("Description must be 200 characters or less")]
    DescriptionTooLong,

    #[msg("You are not authorized to perform this action")]
    Unauthorized,
}