use core::mem::size_of;
use pinocchio::{
    account_info::AccountInfo,
    program_error::ProgramError,
    ProgramResult,
};

use beethoven::Deposit;

/// Your program's deposit accounts (protocol-agnostic)
pub struct DepositAccounts<'info> {
    pub authority: &'info AccountInfo,
}

impl<'info> TryFrom<&'info [AccountInfo]> for DepositAccounts<'info> {
    type Error = ProgramError;

    fn try_from(accounts: &'info [AccountInfo]) -> Result<Self, Self::Error> {
        let [authority, ..] = accounts else {
            return Err(ProgramError::NotEnoughAccountKeys);
        };

        Ok(Self { authority })
    }
}

/// Your program's deposit instruction data
pub struct DepositData {
    pub amount: u64,
}

impl<'a> TryFrom<&'a [u8]> for DepositData {
    type Error = ProgramError;

    fn try_from(data: &'a [u8]) -> Result<Self, Self::Error> {
        if data.len().ne(&size_of::<u64>()) {
            return Err(ProgramError::InvalidInstructionData);
        }

        let amount = u64::from_le_bytes(data.try_into().unwrap());

        Ok(Self { amount })
    }
}

/// Main deposit instruction struct
///
/// This contains both your program-specific accounts and the protocol-specific
/// CPI accounts. The protocol type parameter `P` determines which protocol to use.
pub struct DepositInstruction<'info, P: Deposit<'info>> {
    /// Your program's accounts (authority, etc.)
    fixed_accounts: DepositAccounts<'info>,
    /// Protocol-specific CPI accounts (Kamino, Jupiter, etc.)
    cpi_accounts: P::Accounts,
    /// Parsed instruction data
    instruction_data: DepositData,
}

impl<'a, P: Deposit<'a>> TryFrom<(&'a [u8], &'a [AccountInfo])> for DepositInstruction<'a, P>
where
    P::Accounts: TryFrom<&'a [AccountInfo], Error = ProgramError>,
{
    type Error = ProgramError;

    fn try_from((data, accounts): (&'a [u8], &'a [AccountInfo])) -> Result<Self, Self::Error> {
        // Parse your program's accounts (just authority in this case)
        let fixed_accounts = DepositAccounts::try_from(accounts)?;

        // Parse protocol-specific CPI accounts from remaining accounts
        let cpi_accounts = P::Accounts::try_from(&accounts[size_of::<DepositAccounts<'a>>()..])?;

        // Parse instruction data
        let instruction_data = DepositData::try_from(data)?;

        Ok(Self {
            fixed_accounts,
            cpi_accounts,
            instruction_data,
        })
    }
}

impl<'a, P: Deposit<'a>> DepositInstruction<'a, P> {
    /// Process the deposit instruction
    ///
    /// This will call the appropriate protocol's deposit method based on the type parameter P.
    pub fn process(&self) -> ProgramResult {
        // Perform any program-specific validation here
        // For example, verify the authority is allowed to deposit

        // Call the protocol-specific deposit CPI
        P::deposit(&self.cpi_accounts, self.instruction_data.amount)?;

        Ok(())
    }
}