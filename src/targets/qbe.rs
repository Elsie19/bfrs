use std::{
    fmt::Display,
    ops::{AddAssign, Sub},
};

use qbe::{DataDef, DataItem, Function, Linkage, Module, Type};

use super::target_opt::Target;

pub struct Qbe {
    pointer: usize,
    ssa_ident: usize,
    loop_val: usize,
}

pub enum Op {
    Add,
    Sub,
}

impl Default for Qbe {
    fn default() -> Self {
        Self {
            pointer: 1,
            ssa_ident: 1,
            loop_val: 1,
        }
    }
}

impl AddAssign<usize> for Qbe {
    fn add_assign(&mut self, rhs: usize) {
        self.ssa_ident += rhs;
    }
}

impl Sub<usize> for Qbe {
    type Output = usize;
    fn sub(self, rhs: usize) -> Self::Output {
        self.ssa_ident - rhs
    }
}

impl From<usize> for Qbe {
    fn from(value: usize) -> Self {
        Self {
            ssa_ident: value,
            ..Default::default()
        }
    }
}

impl Display for Qbe {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, ".{}", self.ssa_ident)
    }
}

fn format_mem() -> qbe::Value {
    qbe::Value::Global("mem".to_string())
}

impl Qbe {
    /// Get pointer value.
    pub fn pointer(&self) -> qbe::Value {
        qbe::Value::Temporary(format!(".{}", self.pointer))
    }

    /// Get available ssa value.
    pub fn as_value(&self) -> qbe::Value {
        qbe::Value::Temporary(self.to_string())
    }

    pub fn prev(&self) -> qbe::Value {
        qbe::Value::Temporary(format!(".{}", self.ssa_ident - 1))
    }

    pub fn cond(&mut self) -> (String, String, String) {
        let out = (
            format!("condition.{}", self.loop_val),
            format!("body.{}", self.loop_val),
            format!("join.{}", self.loop_val),
        );
        self.loop_val += 1;
        out
    }

    fn from_stdout(stdout: &str) -> String {
        let mut module = Module::new();
        let data = DataDef::new(
            Linkage::private(),
            "fmt",
            None,
            vec![
                (Type::Byte, DataItem::Str(stdout.to_string())),
                (Type::Byte, DataItem::Const(0)),
            ],
        );
        module.add_data(data);
        let mut func = Function::new(Linkage::public(), "main", vec![], Some(Type::Word));
        func.add_block("start");
        func.add_instr(qbe::Instr::Call(
            "printf".into(),
            vec![(Type::Long, qbe::Value::Global("fmt".into()))],
            Some(1),
        ));
        func.add_instr(qbe::Instr::Ret(Some(qbe::Value::Const(0))));
        module.add_function(func);

        module.to_string()
    }
}

impl Target for Qbe {
    type InstrFormat = ();

    fn from_ir(ir: crate::parse::Ir) -> String {
        if ir.machine.complete {
            return Self::from_stdout(&ir.machine.escaped_string_once());
        }

        let mut table = Qbe::default();
        let mut module = Module::new();
        module.add_data(DataDef::new(
            Linkage::public(),
            "mem",
            Some(1),
            vec![
                (Type::Byte, DataItem::Const(0)),
                (Type::Zero, DataItem::Const(ir.tape_size as u64)),
            ],
        ));

        let mut func = Function::new(Linkage::public(), "main", vec![], Some(Type::Word));
        func.add_block("setup");

        // Pointa (said as Mr. Zozin) time.
        func.assign_instr(table.pointer(), Type::Long, qbe::Instr::Alloc4(4));
        func.add_instr(qbe::Instr::Store(
            Type::Word,
            table.pointer(),
            qbe::Value::Const(ir.pointer as u64),
        ));

        table += 1;

        func.add_block("start");

        // Check if we have precomputed text.
        if ir.machine.stdout.is_some() {
            module.add_data(DataDef::new(
                Linkage::private(),
                "fmt",
                None,
                vec![
                    (Type::Byte, DataItem::Str(ir.machine.escaped_string_once())),
                    (Type::Byte, DataItem::Const(0)),
                ],
            ));
            func.add_instr(qbe::Instr::Call(
                "printf".into(),
                vec![(Type::Long, qbe::Value::Global("fmt".into()))],
                None,
            ));
        }

        do_ir(&mut func, &mut table, ir.into_iter().as_slice());

        func.add_instr(qbe::Instr::Ret(Some(qbe::Value::Const(0))));

        module.add_function(func);

        module.to_string()
    }

    fn format_instr(_instr: crate::parse::Instr) -> Self::InstrFormat {}
}

fn do_ir(func: &mut Function, table: &mut Qbe, ir: &[crate::parse::Instr]) {
    for instr in ir {
        match instr {
            crate::parse::Instr::Inc(x) => {
                func.blocks
                    .last_mut()
                    .unwrap()
                    .add_comment(format!("Inc({x})"));
                inc(func, table, &Op::Add, *x as u64);
            }
            crate::parse::Instr::Dec(x) => {
                func.blocks
                    .last_mut()
                    .unwrap()
                    .add_comment(format!("Dec({x})"));
                inc(func, table, &Op::Sub, *x as u64);
            }
            crate::parse::Instr::IncPtr(x) => {
                func.blocks
                    .last_mut()
                    .unwrap()
                    .add_comment(format!("IncPtr({x})"));
                inc_ptr(func, table, &Op::Add, *x as u64);
            }
            crate::parse::Instr::DecPtr(x) => {
                func.blocks
                    .last_mut()
                    .unwrap()
                    .add_comment(format!("DecPtr({x})"));
                inc_ptr(func, table, &Op::Sub, *x as u64);
            }
            crate::parse::Instr::Jmp(jmp) => {
                let (condition, body, join) = table.cond();
                func.add_block(condition.clone());
                load_pointer_to_ssa(func, table, None);
                func.add_instr(qbe::Instr::Jnz(table.prev(), body.clone(), join.clone()));
                func.add_block(body);
                do_ir(func, table, jmp);
                func.add_instr(qbe::Instr::Jmp(condition));
                func.add_block(join);
            }
            crate::parse::Instr::Input => {
                func.blocks.last_mut().unwrap().add_comment("Input()");
                input(func, table);
            }
            crate::parse::Instr::Output => {
                func.blocks.last_mut().unwrap().add_comment("Output()");
                output(func, table);
            }
            crate::parse::Instr::Clear => {
                func.blocks.last_mut().unwrap().add_comment("Clear()");
                clear(func, table);
            }
            crate::parse::Instr::ScanLeft => do_ir(
                func,
                table,
                &[crate::parse::Instr::Jmp(vec![crate::parse::Instr::DecPtr(
                    1,
                )])],
            ),
            crate::parse::Instr::ScanRight => do_ir(
                func,
                table,
                &[crate::parse::Instr::Jmp(vec![crate::parse::Instr::IncPtr(
                    1,
                )])],
            ),
            crate::parse::Instr::Copy(x) => {
                func.blocks
                    .last_mut()
                    .unwrap()
                    .add_comment(format!("Copy({x})"));
                copy(func, table, *x as i64);
            }
            crate::parse::Instr::SetPtr(x) => set_pointer(func, table, *x as u64),
            crate::parse::Instr::Comment(_) => {}
        }
    }
}

fn load_pointer_to_ssa(func: &mut Function, table: &mut Qbe, offset: Option<u64>) -> qbe::Value {
    func.assign_instr(
        table.as_value(),
        Type::Word,
        qbe::Instr::Load(Type::Word, table.pointer()),
    );
    *table += 1;
    if let Some(offset) = offset {
        func.assign_instr(
            table.as_value(),
            Type::Long,
            qbe::Instr::Add(table.prev(), qbe::Value::Const(offset)),
        );
        *table += 1;
    }
    func.assign_instr(
        table.as_value(),
        Type::Long,
        qbe::Instr::Extsw(table.prev()),
    );
    *table += 1;
    let back = table.as_value();
    func.assign_instr(
        table.as_value(),
        Type::Long,
        qbe::Instr::Add(format_mem(), table.prev()),
    );
    *table += 1;
    func.assign_instr(
        table.as_value(),
        Type::Byte,
        qbe::Instr::Load(Type::UnsignedByte, table.prev()),
    );
    *table += 1;
    back
}

fn load_pointer_to_ssa_without_extends(func: &mut Function, table: &mut Qbe) -> qbe::Value {
    func.assign_instr(
        table.as_value(),
        Type::Word,
        qbe::Instr::Load(Type::Word, table.pointer()),
    );
    *table += 1;
    func.assign_instr(
        table.as_value(),
        Type::Long,
        qbe::Instr::Extsw(table.prev()),
    );
    *table += 1;
    let back = table.as_value();
    func.assign_instr(
        table.as_value(),
        Type::Long,
        qbe::Instr::Add(format_mem(), table.prev()),
    );
    *table += 1;
    back
}

fn inc_ptr(func: &mut Function, table: &mut Qbe, value: &Op, offset: u64) {
    func.assign_instr(
        table.as_value(),
        Type::Word,
        qbe::Instr::Load(Type::Word, table.pointer()),
    );
    *table += 1;
    func.assign_instr(
        table.as_value(),
        Type::Word,
        match value {
            Op::Add => qbe::Instr::Add(table.prev(), qbe::Value::Const(offset)),
            Op::Sub => qbe::Instr::Sub(table.prev(), qbe::Value::Const(offset)),
        },
    );
    func.add_instr(qbe::Instr::Store(
        Type::Word,
        table.pointer(),
        table.as_value(),
    ));
    *table += 1;
}

fn inc(func: &mut Function, table: &mut Qbe, value: &Op, offset: u64) {
    let back = load_pointer_to_ssa(func, table, None);
    func.assign_instr(
        table.as_value(),
        Type::Word,
        match value {
            Op::Add => qbe::Instr::Add(table.prev(), qbe::Value::Const(offset)),
            Op::Sub => qbe::Instr::Sub(table.prev(), qbe::Value::Const(offset)),
        },
    );
    *table += 1;
    func.add_instr(qbe::Instr::Store(Type::Byte, back, table.prev()));
}

fn clear(func: &mut Function, table: &mut Qbe) {
    func.assign_instr(
        table.as_value(),
        Type::Word,
        qbe::Instr::Load(Type::Word, table.pointer()),
    );
    *table += 1;
    func.assign_instr(
        table.as_value(),
        Type::Long,
        qbe::Instr::Extsw(table.prev()),
    );
    *table += 1;
    func.assign_instr(
        table.as_value(),
        Type::Long,
        qbe::Instr::Add(format_mem(), table.prev()),
    );
    func.add_instr(qbe::Instr::Store(
        Type::Byte,
        table.as_value(),
        qbe::Value::Const(0),
    ));
    *table += 1;
}

fn set_pointer(func: &mut Function, table: &mut Qbe, value: u64) {
    func.add_instr(qbe::Instr::Store(
        Type::Word,
        table.pointer(),
        qbe::Value::Const(value),
    ));
}

fn output(func: &mut Function, table: &mut Qbe) {
    load_pointer_to_ssa(func, table, None);
    func.assign_instr(
        table.as_value(),
        Type::Word,
        qbe::Instr::Call("putchar".into(), vec![(Type::Word, table.prev())], None),
    );
}

fn input(func: &mut Function, table: &mut Qbe) {
    func.assign_instr(
        table.as_value(),
        Type::Word,
        qbe::Instr::Call("getchar".into(), vec![], None),
    );
    let back = table.as_value();
    *table += 1;
    load_pointer_to_ssa_without_extends(func, table);
    func.add_instr(qbe::Instr::Store(Type::Byte, table.prev(), back));
    *table += 1;
}

fn copy(func: &mut Function, table: &mut Qbe, value: i64) {
    func.assign_instr(
        table.as_value(),
        Type::Word,
        qbe::Instr::Load(Type::Word, table.pointer()),
    );
    *table += 1;
    // BUG: We can overflow the tape.
    let offset = if value >= 0 {
        qbe::Instr::Add(table.prev(), qbe::Value::Const(value as u64))
    } else {
        qbe::Instr::Sub(table.prev(), qbe::Value::Const(value.unsigned_abs()))
    };
    func.assign_instr(table.as_value(), Type::Word, offset);
    *table += 1;
    func.assign_instr(
        table.as_value(),
        Type::Long,
        qbe::Instr::Extsw(table.prev()),
    );
    *table += 1;
    func.assign_instr(
        table.as_value(),
        Type::Long,
        qbe::Instr::Add(format_mem(), table.prev()),
    );
    let addr_offset = table.as_value();
    *table += 1;
    func.assign_instr(
        table.as_value(),
        Type::Word,
        qbe::Instr::Load(Type::SignedByte, addr_offset.clone()),
    );
    *table += 1;
    func.assign_instr(
        table.as_value(),
        Type::Word,
        qbe::Instr::Extsb(table.prev()),
    );
    let val_at_offset = table.as_value();
    *table += 1;

    func.assign_instr(
        table.as_value(),
        Type::Word,
        qbe::Instr::Load(Type::Word, table.pointer()),
    );
    *table += 1;
    func.assign_instr(
        table.as_value(),
        Type::Long,
        qbe::Instr::Extsw(table.prev()),
    );
    *table += 1;
    func.assign_instr(
        table.as_value(),
        Type::Long,
        qbe::Instr::Add(format_mem(), table.prev()),
    );
    *table += 1;
    func.assign_instr(
        table.as_value(),
        Type::Word,
        qbe::Instr::Load(Type::SignedByte, table.prev()),
    );
    *table += 1;
    func.assign_instr(
        table.as_value(),
        Type::Word,
        qbe::Instr::Extsb(table.prev()),
    );
    let val_at_p = table.as_value();
    *table += 1;

    func.assign_instr(
        table.as_value(),
        Type::Word,
        qbe::Instr::Add(val_at_offset, val_at_p),
    );
    let sum = table.as_value();
    *table += 1;

    func.add_instr(qbe::Instr::Store(Type::Byte, addr_offset, sum));
    *table += 1;
}
