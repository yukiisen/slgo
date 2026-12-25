use super::ast::*;
use super::parser::ParserError;

type Result = std::result::Result<(), ParserError>;

pub fn analyze_program(program: &Program) -> Result {
    Ok(())
}

fn check_assignments(instructions: &[Instruction], program: &Program) -> Result {
    for inst in instructions {
        match inst {
            // Instruction::Assign { lhs } if program => {}
            _ => {}
        }
    }

    Ok(())
}
