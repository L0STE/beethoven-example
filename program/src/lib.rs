#![no_std]

use pinocchio::{
    ProgramResult, account_info::AccountInfo, nostd_panic_handler, program_entrypoint, program_error::ProgramError, pubkey::Pubkey
};
use beethoven::*;

pub mod instructions;
use instructions::*;

program_entrypoint!(process_instruction);

nostd_panic_handler!();

// 22222222222222222222222222222222
pub const ID: Pubkey = [
    0x32, 0x32, 0x32, 0x32, 0x32, 0x32, 0x32, 0x32, 
    0x32, 0x32, 0x32, 0x32, 0x32, 0x32, 0x32, 0x32,
    0x32, 0x32, 0x32, 0x32, 0x32, 0x32, 0x32, 0x32,
    0x32, 0x32, 0x32, 0x32, 0x32, 0x32, 0x32, 0x32,
];

fn process_instruction<'info>(
    _program_id: &[u8; 32],
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    // First byte is the discriminator
    let (discriminator, data) = instruction_data.split_first()
        .ok_or(ProgramError::InvalidInstructionData)?;

    match discriminator {
        &0 => {
            let (cpi_discriminator, data) = data.split_first()
                .ok_or(ProgramError::InvalidInstructionData)?;
            match cpi_discriminator {
                &0 => {
                    DepositInstruction::<Kamino>::try_from((data, accounts))?.process()
                }
                &1 => {
                    DepositInstruction::<JupiterEarn>::try_from((data, accounts))?.process()
                }
                _ => Err(ProgramError::InvalidInstructionData),
            }
        }
        _ => Err(ProgramError::InvalidInstructionData),
    }
}