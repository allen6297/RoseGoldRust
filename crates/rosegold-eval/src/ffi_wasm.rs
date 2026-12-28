//! Browser builds cannot load native libraries or Lua.

use rosegold_syntax::FnDecl;

use crate::interp::{Halt, Interp};
use crate::value::Value;

#[derive(Default)]
pub struct Cache;

pub fn call(
    ip: &mut Interp,
    _func: &FnDecl,
    _args: &[Value],
    line: u32,
    col: u32,
) -> Result<Value, Halt> {
    Err(ip.runtime("extern is not available on the web", line, col))
}

pub(crate) fn call_value(
    ip: &mut Interp,
    _name: &str,
    _args: &[Value],
    line: u32,
    col: u32,
) -> Result<Value, Halt> {
    Err(ip.runtime("extern is not available on the web", line, col))
}
