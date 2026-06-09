mod source_instructions;
mod sink_instructions;
mod filter_instructions;

use source_instructions::create_file_source;
use sink_instructions::create_file_sink;
use filter_instructions::{
    add_include_filter,
    add_exclude_filter,
    add_highlight_filter,
};

use ubercore::instruction_parser::InstructionCallback;

use crate::instructions::source_instructions::create_uart_source;


pub(crate) fn get_instructions() -> Vec<(&'static str, InstructionCallback)> {
    vec![
        // Source instructions
        (":in_file", create_file_source),
        (":in_uart", create_uart_source),
        // Sink instructions
        (":out_file", create_file_sink),
        // Filter instructions
        (":fi", add_include_filter),
        (":fe", add_exclude_filter),
        (":fh", add_highlight_filter),
    ]
}

