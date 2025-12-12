use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::{program_error::ProgramError, pubkey::Pubkey,entrypoint,account_info::{next_account_info, AccountInfo},msg};



#[derive(BorshSerialize, BorshDeserialize, Debug)]
struct MyData {
    pub value: i64,
}

#[derive(BorshSerialize, BorshDeserialize)]
enum Instruction{
    Init,
    Double,
    Half,
    Add{value: i64},
    Subtract{value: i64}
}