#![allow(dead_code)]

use std::collections::HashMap;
use std::io::Write;

use crate::parser::{BinOp, Expr, Pattern, Stmt, UnaryOp};

#[derive(Clone, Debug)]
pub enum Value {
    Int(i64),
    Float(f64),
    Bool(bool),
    Str(String),
    Vec(Vec<Value>),
    Struct {
        name: String,
        fields: HashMap<String, Value>,
    },
    Function {
        params: Vec<(String, String)>,
        body: Vec<Stmt>,
        closure: Environment,
    },
    Unit,
    Return(Box<Value>),
    Break,
    Continue,
}

impl std::fmt::Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Value::Int(n) => write!(f, "{}", n),
            Value::Float(n) => {
                if n.fract() == 0.0 {
                    write!(f, "{}", n)
                } else {
                    write!(f, "{}", n)
                }
            }
            Value::Bool(b) => write!(f, "{}", b),
            Value::Str(s) => write!(f, "{}", s),
            Value::Vec(v) => {
                write!(f, "[")?;
                for (i, val) in v.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}", val)?;
                }
                write!(f, "]")
            }
            Value::Struct { name, fields } => {
                write!(f, "{} {{", name)?;
                let mut sorted: Vec<_> = fields.iter().collect();
                sorted.sort_by_key(|(k, _)| (*k).clone());
                for (i, (k, v)) in sorted.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}: {}", k, v)?;
                }
                write!(f, "}}")
            }
            Value::Function { .. } => write!(f, "<function>"),
            Value::Unit => write!(f, "()"),
            Value::Return(v) => write!(f, "{}", v),
            Value::Break => write!(f, "<break>"),
            Value::Continue => write!(f, "<continue>"),
        }
    }
}

impl Value {
    pub fn debug_fmt(&self) -> String {
        match self {
            Value::Str(s) => format!("{:?}", s),
            Value::Vec(v) => {
                let inner: Vec<String> = v.iter().map(|x| x.debug_fmt()).collect();
                format!("[{}]", inner.join(", "))
            }
            other => format!("{}", other),
        }
    }

    fn is_truthy(&self) -> bool {
        match self {
            Value::Bool(b) => *b,
            Value::Int(n) => *n != 0,
            Value::Unit => false,
            _ => true,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Environment {
    scopes: Vec<HashMap<String, Value>>,
}

impl Environment {
    pub fn new() -> Self {
        Environment {
            scopes: vec![HashMap::new()],
        }
    }

    pub fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    pub fn pop_scope(&mut self) {
        if self.scopes.len() > 1 {
            self.scopes.pop();
        }
    }

    pub fn get(&self, name: &str) -> Option<&Value> {
        for scope in self.scopes.iter().rev() {
            if let Some(v) = scope.get(name) {
                return Some(v);
            }
        }
        None
    }

    pub fn set(&mut self, name: String, value: Value) {
        // Try to update existing variable in any scope
        for scope in self.scopes.iter_mut().rev() {
            if scope.contains_key(&name) {
                scope.insert(name, value);
                return;
            }
        }
        // Otherwise define in current scope
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name, value);
        }
    }

    pub fn define(&mut self, name: String, value: Value) {
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name, value);
        }
    }
}

pub struct Interpreter {
    pub env: Environment,
    pub output: Box<dyn Write>,
}

impl Interpreter {
    pub fn new(output: Box<dyn Write>) -> Self {
        Interpreter {
            env: Environment::new(),
            output,
        }
    }

    pub fn run_program(&mut self, stmts: &[Stmt]) -> Result<Value, String> {
        // Register all top-level fn/struct definitions, then run non-definition statements.
        // Callers are responsible for invoking main() when running a file.
        let mut last = Value::Unit;
        for stmt in stmts {
            last = self.exec_stmt(stmt)?;
            if let Value::Return(_) = &last {
                return Ok(last);
            }
        }
        Ok(last)
    }

    fn exec_stmt(&mut self, stmt: &Stmt) -> Result<Value, String> {
        match stmt {
            Stmt::Let { name, mutable: _, value } => {
                let val = if let Some(expr) = value {
                    self.eval_expr(expr)?
                } else {
                    Value::Unit
                };
                self.env.define(name.clone(), val);
                Ok(Value::Unit)
            }
            Stmt::ExprStmt(expr) => self.eval_expr(expr),
            Stmt::Return(expr) => {
                let val = if let Some(e) = expr {
                    self.eval_expr(e)?
                } else {
                    Value::Unit
                };
                Ok(Value::Return(Box::new(val)))
            }
            Stmt::FnDef { name, params, body, return_type: _ } => {
                let func = Value::Function {
                    params: params.clone(),
                    body: body.clone(),
                    closure: self.env.clone(),
                };
                self.env.define(name.clone(), func);
                Ok(Value::Unit)
            }
            Stmt::StructDef { name, fields } => {
                // Store struct definition as a special value
                // We'll use a Function-like approach: store the struct blueprint
                let struct_def = Value::Function {
                    params: fields.iter().map(|(n, t)| (n.clone(), t.clone())).collect(),
                    body: vec![],
                    closure: Environment::new(),
                };
                self.env.define(name.clone(), struct_def);
                Ok(Value::Unit)
            }
            Stmt::While { condition, body } => {
                loop {
                    let cond = self.eval_expr(condition)?;
                    if !cond.is_truthy() {
                        break;
                    }
                    self.env.push_scope();
                    let result = self.exec_block(body)?;
                    self.env.pop_scope();
                    match result {
                        Value::Break => break,
                        Value::Continue => continue,
                        Value::Return(_) => return Ok(result),
                        _ => {}
                    }
                }
                Ok(Value::Unit)
            }
            Stmt::For { var, iter, body } => {
                let iter_val = self.eval_expr(iter)?;
                match iter_val {
                    Value::Vec(items) => {
                        for item in items {
                            self.env.push_scope();
                            self.env.define(var.clone(), item);
                            let result = self.exec_block(body)?;
                            self.env.pop_scope();
                            match result {
                                Value::Break => break,
                                Value::Continue => continue,
                                Value::Return(_) => return Ok(result),
                                _ => {}
                            }
                        }
                    }
                    Value::Str(s) => {
                        for ch in s.chars() {
                            self.env.push_scope();
                            self.env.define(var.clone(), Value::Str(ch.to_string()));
                            let result = self.exec_block(body)?;
                            self.env.pop_scope();
                            match result {
                                Value::Break => break,
                                Value::Continue => continue,
                                Value::Return(_) => return Ok(result),
                                _ => {}
                            }
                        }
                    }
                    other => return Err(format!("Cannot iterate over {:?}", other)),
                }
                Ok(Value::Unit)
            }
            Stmt::Break => Ok(Value::Break),
            Stmt::Continue => Ok(Value::Continue),
        }
    }

    fn exec_block(&mut self, stmts: &[Stmt]) -> Result<Value, String> {
        let mut last = Value::Unit;
        for stmt in stmts {
            last = self.exec_stmt(stmt)?;
            match &last {
                Value::Return(_) | Value::Break | Value::Continue => return Ok(last),
                _ => {}
            }
        }
        Ok(last)
    }

    pub fn eval_expr(&mut self, expr: &Expr) -> Result<Value, String> {
        match expr {
            Expr::Integer(n) => Ok(Value::Int(*n)),
            Expr::Float(f) => Ok(Value::Float(*f)),
            Expr::Bool(b) => Ok(Value::Bool(*b)),
            Expr::StringLit(s) => Ok(Value::Str(s.clone())),
            Expr::Identifier(name) => {
                self.env
                    .get(name)
                    .cloned()
                    .ok_or_else(|| format!("Undefined variable: {}", name))
            }
            Expr::BinaryOp { op, left, right } => {
                let l = self.eval_expr(left)?;
                let r = self.eval_expr(right)?;
                self.eval_binop(op, l, r)
            }
            Expr::UnaryOp { op, operand } => {
                let val = self.eval_expr(operand)?;
                match op {
                    UnaryOp::Neg => match val {
                        Value::Int(n) => Ok(Value::Int(-n)),
                        Value::Float(f) => Ok(Value::Float(-f)),
                        _ => Err(format!("Cannot negate {:?}", val)),
                    },
                    UnaryOp::Not => match val {
                        Value::Bool(b) => Ok(Value::Bool(!b)),
                        Value::Int(n) => Ok(Value::Bool(n == 0)),
                        _ => Err(format!("Cannot apply ! to {:?}", val)),
                    },
                }
            }
            Expr::Assign { name, value } => {
                let val = self.eval_expr(value)?;
                self.env.set(name.clone(), val);
                Ok(Value::Unit)
            }
            Expr::CompoundAssign { name, op, value } => {
                let current = self.env
                    .get(name)
                    .cloned()
                    .ok_or_else(|| format!("Undefined variable: {}", name))?;
                let rhs = self.eval_expr(value)?;
                let result = self.eval_binop(op, current, rhs)?;
                self.env.set(name.clone(), result);
                Ok(Value::Unit)
            }
            Expr::IndexAssign { object, index, value } => {
                let idx = self.eval_expr(index)?;
                let val = self.eval_expr(value)?;
                // Get the object name from the expression
                let name = match object.as_ref() {
                    Expr::Identifier(n) => n.clone(),
                    _ => return Err("Can only index-assign to identifiers".to_string()),
                };
                let vec_val = self.env
                    .get(&name)
                    .cloned()
                    .ok_or_else(|| format!("Undefined variable: {}", name))?;
                match (vec_val, idx) {
                    (Value::Vec(mut items), Value::Int(i)) => {
                        let idx = if i < 0 {
                            (items.len() as i64 + i) as usize
                        } else {
                            i as usize
                        };
                        if idx < items.len() {
                            items[idx] = val;
                            self.env.set(name, Value::Vec(items));
                            Ok(Value::Unit)
                        } else {
                            Err(format!("Index {} out of bounds", i))
                        }
                    }
                    _ => Err("Invalid index assignment".to_string()),
                }
            }
            Expr::FieldAssign { object, field, value } => {
                let val = self.eval_expr(value)?;
                let name = match object.as_ref() {
                    Expr::Identifier(n) => n.clone(),
                    _ => return Err("Can only field-assign to identifiers".to_string()),
                };
                let struct_val = self.env
                    .get(&name)
                    .cloned()
                    .ok_or_else(|| format!("Undefined variable: {}", name))?;
                match struct_val {
                    Value::Struct { name: sname, mut fields } => {
                        fields.insert(field.clone(), val);
                        self.env.set(name, Value::Struct { name: sname, fields });
                        Ok(Value::Unit)
                    }
                    _ => Err(format!("Cannot set field on non-struct")),
                }
            }
            Expr::Call { name, args } => {
                let evaluated_args: Result<Vec<Value>, String> =
                    args.iter().map(|a| self.eval_expr(a)).collect();
                let evaluated_args = evaluated_args?;

                // Check built-in functions
                match name.as_str() {
                    "len" => {
                        if let Some(v) = evaluated_args.first() {
                            return Ok(Value::Int(self.value_len(v)? as i64));
                        }
                        return Err("len requires one argument".to_string());
                    }
                    "push" => {
                        return Err("Use vec.push() method syntax".to_string());
                    }
                    _ => {}
                }

                let func = self.env
                    .get(name)
                    .cloned()
                    .ok_or_else(|| format!("Undefined function: {}", name))?;
                self.call_function_named(func, evaluated_args, Some(name))
            }
            Expr::MethodCall { object, method, args } => {
                let obj_val = self.eval_expr(object)?;
                let evaluated_args: Result<Vec<Value>, String> =
                    args.iter().map(|a| self.eval_expr(a)).collect();
                let evaluated_args = evaluated_args?;
                self.eval_method_call(object, obj_val, method, evaluated_args)
            }
            Expr::Index { object, index } => {
                let obj = self.eval_expr(object)?;
                let idx = self.eval_expr(index)?;
                match (obj, idx) {
                    (Value::Vec(items), Value::Int(i)) => {
                        let idx = if i < 0 {
                            (items.len() as i64 + i) as usize
                        } else {
                            i as usize
                        };
                        items.get(idx)
                            .cloned()
                            .ok_or_else(|| format!("Index {} out of bounds", i))
                    }
                    (Value::Str(s), Value::Int(i)) => {
                        let chars: Vec<char> = s.chars().collect();
                        let idx = if i < 0 {
                            (chars.len() as i64 + i) as usize
                        } else {
                            i as usize
                        };
                        chars.get(idx)
                            .map(|c| Value::Str(c.to_string()))
                            .ok_or_else(|| format!("String index {} out of bounds", i))
                    }
                    (obj, idx) => Err(format!("Cannot index {:?} with {:?}", obj, idx)),
                }
            }
            Expr::FieldAccess { object, field } => {
                let obj = self.eval_expr(object)?;
                match obj {
                    Value::Struct { fields, .. } => {
                        fields.get(field)
                            .cloned()
                            .ok_or_else(|| format!("No field '{}' on struct", field))
                    }
                    _ => Err(format!("Cannot access field '{}' on non-struct", field)),
                }
            }
            Expr::Array(elements) => {
                let vals: Result<Vec<Value>, String> =
                    elements.iter().map(|e| self.eval_expr(e)).collect();
                Ok(Value::Vec(vals?))
            }
            Expr::VecMacro(elements) => {
                let vals: Result<Vec<Value>, String> =
                    elements.iter().map(|e| self.eval_expr(e)).collect();
                Ok(Value::Vec(vals?))
            }
            Expr::Range { start, end, inclusive } => {
                let s = self.eval_expr(start)?;
                let e = self.eval_expr(end)?;
                match (s, e) {
                    (Value::Int(start), Value::Int(end)) => {
                        let range: Vec<Value> = if *inclusive {
                            (start..=end).map(Value::Int).collect()
                        } else {
                            (start..end).map(Value::Int).collect()
                        };
                        Ok(Value::Vec(range))
                    }
                    _ => Err("Range endpoints must be integers".to_string()),
                }
            }
            Expr::Block(stmts) => {
                self.env.push_scope();
                let result = self.exec_block(stmts)?;
                self.env.pop_scope();
                Ok(result)
            }
            Expr::If { condition, then_branch, else_branch } => {
                let cond = self.eval_expr(condition)?;
                if cond.is_truthy() {
                    self.eval_expr(then_branch)
                } else if let Some(else_br) = else_branch {
                    self.eval_expr(else_br)
                } else {
                    Ok(Value::Unit)
                }
            }
            Expr::Match { subject, arms } => {
                let val = self.eval_expr(subject)?;
                for arm in arms {
                    if self.matches_pattern(&val, &arm.pattern)? {
                        self.env.push_scope();
                        // Bind identifiers in pattern
                        self.bind_pattern(&val, &arm.pattern);
                        let result = self.eval_expr(&arm.body)?;
                        self.env.pop_scope();
                        return Ok(result);
                    }
                }
                Err("No match arm matched".to_string())
            }
            Expr::Println(args) => {
                let output = self.format_args(args)?;
                writeln!(self.output, "{}", output)
                    .map_err(|e| format!("Write error: {}", e))?;
                Ok(Value::Unit)
            }
            Expr::Format(args) => {
                let output = self.format_args(args)?;
                Ok(Value::Str(output))
            }
            Expr::StructInit { name, fields } => {
                let mut field_map = HashMap::new();
                for (fname, fexpr) in fields {
                    field_map.insert(fname.clone(), self.eval_expr(fexpr)?);
                }
                Ok(Value::Struct {
                    name: name.clone(),
                    fields: field_map,
                })
            }
        }
    }

    fn format_args(&mut self, args: &[Expr]) -> Result<String, String> {
        if args.is_empty() {
            return Ok(String::new());
        }

        let first = self.eval_expr(&args[0])?;
        match first {
            Value::Str(fmt) => {
                if args.len() == 1 {
                    return Ok(fmt);
                }
                let rest: Result<Vec<Value>, String> =
                    args[1..].iter().map(|a| self.eval_expr(a)).collect();
                let rest = rest?;
                self.format_string(&fmt, &rest)
            }
            other => Ok(format!("{}", other)),
        }
    }

    fn format_string(&self, fmt: &str, args: &[Value]) -> Result<String, String> {
        let mut result = String::new();
        let mut arg_idx = 0;
        let chars: Vec<char> = fmt.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            if chars[i] == '{' {
                if i + 1 < chars.len() && chars[i + 1] == '{' {
                    result.push('{');
                    i += 2;
                } else {
                    // Find closing }
                    let start = i;
                    i += 1;
                    let mut spec = String::new();
                    while i < chars.len() && chars[i] != '}' {
                        spec.push(chars[i]);
                        i += 1;
                    }
                    if i < chars.len() {
                        i += 1; // consume }
                    }
                    if arg_idx < args.len() {
                        let val = &args[arg_idx];
                        arg_idx += 1;
                        if spec.contains(":?") || spec == "?" {
                            result.push_str(&val.debug_fmt());
                        } else if spec.contains(":.") {
                            // precision formatting for floats
                            if let Value::Float(f) = val {
                                // parse precision
                                if let Some(pos) = spec.find('.') {
                                    let prec: usize = spec[pos+1..].trim_end_matches(|c: char| !c.is_ascii_digit())
                                        .parse().unwrap_or(2);
                                    result.push_str(&format!("{:.prec$}", f, prec=prec));
                                } else {
                                    result.push_str(&format!("{}", val));
                                }
                            } else {
                                result.push_str(&format!("{}", val));
                            }
                        } else {
                            result.push_str(&format!("{}", val));
                        }
                    } else {
                        // No arg - put placeholder back
                        let _ = start; // suppress unused warning
                        result.push_str("{}");
                    }
                }
            } else if chars[i] == '}' && i + 1 < chars.len() && chars[i + 1] == '}' {
                result.push('}');
                i += 2;
            } else {
                result.push(chars[i]);
                i += 1;
            }
        }
        Ok(result)
    }

    fn matches_pattern(&self, val: &Value, pattern: &Pattern) -> Result<bool, String> {
        match pattern {
            Pattern::Wildcard => Ok(true),
            Pattern::Identifier(_) => Ok(true), // will bind in exec
            Pattern::Literal(lit) => Ok(self.values_equal(val, lit)),
            Pattern::RangeInclusive(start, end) => {
                if let Value::Int(n) = val {
                    Ok(*n >= *start && *n <= *end)
                } else {
                    Ok(false)
                }
            }
            Pattern::RangeExclusive(start, end) => {
                if let Value::Int(n) = val {
                    Ok(*n >= *start && *n < *end)
                } else {
                    Ok(false)
                }
            }
            Pattern::Or(patterns) => {
                for p in patterns {
                    if self.matches_pattern(val, p)? {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
        }
    }

    fn bind_pattern(&mut self, val: &Value, pattern: &Pattern) {
        if let Pattern::Identifier(name) = pattern {
            if name != "_" {
                self.env.define(name.clone(), val.clone());
            }
        }
    }

    fn values_equal(&self, a: &Value, b: &Value) -> bool {
        match (a, b) {
            (Value::Int(x), Value::Int(y)) => x == y,
            (Value::Float(x), Value::Float(y)) => x == y,
            (Value::Bool(x), Value::Bool(y)) => x == y,
            (Value::Str(x), Value::Str(y)) => x == y,
            (Value::Unit, Value::Unit) => true,
            _ => false,
        }
    }

    fn value_len(&self, val: &Value) -> Result<usize, String> {
        match val {
            Value::Vec(v) => Ok(v.len()),
            Value::Str(s) => Ok(s.len()),
            _ => Err(format!("Cannot get length of {:?}", val)),
        }
    }

    fn eval_method_call(
        &mut self,
        _object_expr: &Expr,
        obj_val: Value,
        method: &str,
        args: Vec<Value>,
    ) -> Result<Value, String> {
        match obj_val {
            Value::Vec(mut items) => {
                match method {
                    "len" => Ok(Value::Int(items.len() as i64)),
                    "push" => {
                        if let Some(val) = args.into_iter().next() {
                            items.push(val);
                        }
                        // We need to update the variable
                        // For now we return the updated vec
                        // The caller needs to handle this specially
                        // We'll use a workaround: return new vec and let caller assign
                        // But we can't easily do this without knowing the variable name
                        // We'll handle this via the object expression
                        self.update_vec_var(_object_expr, items)?;
                        Ok(Value::Unit)
                    }
                    "pop" => {
                        let popped = items.pop();
                        self.update_vec_var(_object_expr, items)?;
                        Ok(popped.unwrap_or(Value::Unit))
                    }
                    "contains" => {
                        if let Some(val) = args.first() {
                            Ok(Value::Bool(items.iter().any(|i| self.values_equal(i, val))))
                        } else {
                            Err("contains requires one argument".to_string())
                        }
                    }
                    "is_empty" => Ok(Value::Bool(items.is_empty())),
                    "first" => Ok(items.first().cloned().unwrap_or(Value::Unit)),
                    "last" => Ok(items.last().cloned().unwrap_or(Value::Unit)),
                    "remove" => {
                        if let Some(Value::Int(i)) = args.first() {
                            let idx = *i as usize;
                            if idx < items.len() {
                                let removed = items.remove(idx);
                                self.update_vec_var(_object_expr, items)?;
                                Ok(removed)
                            } else {
                                Err(format!("Index {} out of bounds", i))
                            }
                        } else {
                            Err("remove requires an integer argument".to_string())
                        }
                    }
                    "sort" => {
                        items.sort_by(|a, b| {
                            match (a, b) {
                                (Value::Int(x), Value::Int(y)) => x.cmp(y),
                                (Value::Float(x), Value::Float(y)) => x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal),
                                (Value::Str(x), Value::Str(y)) => x.cmp(y),
                                _ => std::cmp::Ordering::Equal,
                            }
                        });
                        self.update_vec_var(_object_expr, items)?;
                        Ok(Value::Unit)
                    }
                    "join" => {
                        let sep = match args.first() {
                            Some(Value::Str(s)) => s.clone(),
                            _ => String::new(),
                        };
                        let parts: Vec<String> = items.iter().map(|v| format!("{}", v)).collect();
                        Ok(Value::Str(parts.join(&sep)))
                    }
                    "iter" => Ok(Value::Vec(items)), // simplified: just return the vec
                    _ => Err(format!("Unknown Vec method: {}", method)),
                }
            }
            Value::Str(s) => {
                match method {
                    "len" => Ok(Value::Int(s.len() as i64)),
                    "to_uppercase" => Ok(Value::Str(s.to_uppercase())),
                    "to_lowercase" => Ok(Value::Str(s.to_lowercase())),
                    "trim" => Ok(Value::Str(s.trim().to_string())),
                    "is_empty" => Ok(Value::Bool(s.is_empty())),
                    "contains" => {
                        if let Some(Value::Str(pat)) = args.first() {
                            Ok(Value::Bool(s.contains(pat.as_str())))
                        } else {
                            Err("contains requires a string argument".to_string())
                        }
                    }
                    "starts_with" => {
                        if let Some(Value::Str(pat)) = args.first() {
                            Ok(Value::Bool(s.starts_with(pat.as_str())))
                        } else {
                            Err("starts_with requires a string argument".to_string())
                        }
                    }
                    "ends_with" => {
                        if let Some(Value::Str(pat)) = args.first() {
                            Ok(Value::Bool(s.ends_with(pat.as_str())))
                        } else {
                            Err("ends_with requires a string argument".to_string())
                        }
                    }
                    "replace" => {
                        if args.len() >= 2 {
                            if let (Value::Str(from), Value::Str(to)) = (&args[0], &args[1]) {
                                return Ok(Value::Str(s.replace(from.as_str(), to.as_str())));
                            }
                        }
                        Err("replace requires two string arguments".to_string())
                    }
                    "split" => {
                        if let Some(Value::Str(pat)) = args.first() {
                            let parts: Vec<Value> = s.split(pat.as_str())
                                .map(|p| Value::Str(p.to_string()))
                                .collect();
                            Ok(Value::Vec(parts))
                        } else {
                            Err("split requires a string argument".to_string())
                        }
                    }
                    "chars" => {
                        let chars: Vec<Value> = s.chars()
                            .map(|c| Value::Str(c.to_string()))
                            .collect();
                        Ok(Value::Vec(chars))
                    }
                    "parse" => {
                        // Try to parse as integer first, then float
                        if let Ok(n) = s.parse::<i64>() {
                            Ok(Value::Int(n))
                        } else if let Ok(f) = s.parse::<f64>() {
                            Ok(Value::Float(f))
                        } else {
                            Err(format!("Cannot parse '{}' as number", s))
                        }
                    }
                    "to_string" => Ok(Value::Str(s)),
                    "repeat" => {
                        if let Some(Value::Int(n)) = args.first() {
                            Ok(Value::Str(s.repeat(*n as usize)))
                        } else {
                            Err("repeat requires an integer argument".to_string())
                        }
                    }
                    _ => Err(format!("Unknown String method: {}", method)),
                }
            }
            Value::Int(n) => {
                match method {
                    "to_string" => Ok(Value::Str(n.to_string())),
                    "abs" => Ok(Value::Int(n.abs())),
                    "pow" => {
                        if let Some(Value::Int(exp)) = args.first() {
                            Ok(Value::Int(n.pow(*exp as u32)))
                        } else {
                            Err("pow requires an integer argument".to_string())
                        }
                    }
                    _ => Err(format!("Unknown Int method: {}", method)),
                }
            }
            Value::Float(f) => {
                match method {
                    "to_string" => Ok(Value::Str(f.to_string())),
                    "abs" => Ok(Value::Float(f.abs())),
                    "sqrt" => Ok(Value::Float(f.sqrt())),
                    "floor" => Ok(Value::Float(f.floor())),
                    "ceil" => Ok(Value::Float(f.ceil())),
                    "round" => Ok(Value::Float(f.round())),
                    "powi" => {
                        if let Some(Value::Int(exp)) = args.first() {
                            Ok(Value::Float(f.powi(*exp as i32)))
                        } else {
                            Err("powi requires an integer argument".to_string())
                        }
                    }
                    "powf" => {
                        if let Some(Value::Float(exp)) = args.first() {
                            Ok(Value::Float(f.powf(*exp)))
                        } else {
                            Err("powf requires a float argument".to_string())
                        }
                    }
                    _ => Err(format!("Unknown Float method: {}", method)),
                }
            }
            _ => Err(format!("Cannot call method '{}' on {:?}", method, obj_val)),
        }
    }

    fn update_vec_var(&mut self, expr: &Expr, new_items: Vec<Value>) -> Result<(), String> {
        match expr {
            Expr::Identifier(name) => {
                self.env.set(name.clone(), Value::Vec(new_items));
                Ok(())
            }
            _ => {
                // Can't update non-identifier - ignore silently
                Ok(())
            }
        }
    }

    fn call_function(&mut self, func: Value, args: Vec<Value>) -> Result<Value, String> {
        self.call_function_named(func, args, None)
    }

    fn call_function_named(&mut self, func: Value, args: Vec<Value>, name: Option<&str>) -> Result<Value, String> {
        match func.clone() {
            Value::Function { params, body, closure } => {
                // Save current env, set up closure env
                let old_env = std::mem::replace(&mut self.env, closure);
                self.env.push_scope();
                // Allow recursive calls: define the function by name in its own scope
                if let Some(fn_name) = name {
                    self.env.define(fn_name.to_string(), func);
                }
                for ((param_name, _), arg) in params.iter().zip(args.iter()) {
                    self.env.define(param_name.clone(), arg.clone());
                }
                let result = self.exec_block(&body)?;
                self.env.pop_scope();
                self.env = old_env;
                // Unwrap return value
                match result {
                    Value::Return(v) => Ok(*v),
                    other => Ok(other),
                }
            }
            _ => Err(format!("Cannot call non-function: {:?}", func)),
        }
    }

    fn eval_binop(&self, op: &BinOp, left: Value, right: Value) -> Result<Value, String> {
        match op {
            BinOp::Add => match (left, right) {
                (Value::Int(a), Value::Int(b)) => Ok(Value::Int(a + b)),
                (Value::Float(a), Value::Float(b)) => Ok(Value::Float(a + b)),
                (Value::Float(a), Value::Int(b)) => Ok(Value::Float(a + b as f64)),
                (Value::Int(a), Value::Float(b)) => Ok(Value::Float(a as f64 + b)),
                (Value::Str(a), Value::Str(b)) => Ok(Value::Str(a + &b)),
                (Value::Str(a), Value::Int(b)) => Ok(Value::Str(a + &b.to_string())),
                (Value::Str(a), Value::Float(b)) => Ok(Value::Str(a + &b.to_string())),
                (l, r) => Err(format!("Cannot add {:?} and {:?}", l, r)),
            },
            BinOp::Sub => match (left, right) {
                (Value::Int(a), Value::Int(b)) => Ok(Value::Int(a - b)),
                (Value::Float(a), Value::Float(b)) => Ok(Value::Float(a - b)),
                (Value::Float(a), Value::Int(b)) => Ok(Value::Float(a - b as f64)),
                (Value::Int(a), Value::Float(b)) => Ok(Value::Float(a as f64 - b)),
                (l, r) => Err(format!("Cannot subtract {:?} and {:?}", l, r)),
            },
            BinOp::Mul => match (left, right) {
                (Value::Int(a), Value::Int(b)) => Ok(Value::Int(a * b)),
                (Value::Float(a), Value::Float(b)) => Ok(Value::Float(a * b)),
                (Value::Float(a), Value::Int(b)) => Ok(Value::Float(a * b as f64)),
                (Value::Int(a), Value::Float(b)) => Ok(Value::Float(a as f64 * b)),
                (l, r) => Err(format!("Cannot multiply {:?} and {:?}", l, r)),
            },
            BinOp::Div => match (left, right) {
                (Value::Int(a), Value::Int(b)) => {
                    if b == 0 { Err("Division by zero".to_string()) } else { Ok(Value::Int(a / b)) }
                }
                (Value::Float(a), Value::Float(b)) => Ok(Value::Float(a / b)),
                (Value::Float(a), Value::Int(b)) => Ok(Value::Float(a / b as f64)),
                (Value::Int(a), Value::Float(b)) => Ok(Value::Float(a as f64 / b)),
                (l, r) => Err(format!("Cannot divide {:?} and {:?}", l, r)),
            },
            BinOp::Mod => match (left, right) {
                (Value::Int(a), Value::Int(b)) => {
                    if b == 0 { Err("Modulo by zero".to_string()) } else { Ok(Value::Int(a % b)) }
                }
                (l, r) => Err(format!("Cannot mod {:?} and {:?}", l, r)),
            },
            BinOp::Eq => Ok(Value::Bool(self.values_equal(&left, &right))),
            BinOp::NotEq => Ok(Value::Bool(!self.values_equal(&left, &right))),
            BinOp::Lt => match (left, right) {
                (Value::Int(a), Value::Int(b)) => Ok(Value::Bool(a < b)),
                (Value::Float(a), Value::Float(b)) => Ok(Value::Bool(a < b)),
                (Value::Float(a), Value::Int(b)) => Ok(Value::Bool(a < b as f64)),
                (Value::Int(a), Value::Float(b)) => Ok(Value::Bool((a as f64) < b)),
                (Value::Str(a), Value::Str(b)) => Ok(Value::Bool(a < b)),
                (l, r) => Err(format!("Cannot compare {:?} and {:?}", l, r)),
            },
            BinOp::Gt => match (left, right) {
                (Value::Int(a), Value::Int(b)) => Ok(Value::Bool(a > b)),
                (Value::Float(a), Value::Float(b)) => Ok(Value::Bool(a > b)),
                (Value::Float(a), Value::Int(b)) => Ok(Value::Bool(a > b as f64)),
                (Value::Int(a), Value::Float(b)) => Ok(Value::Bool((a as f64) > b)),
                (Value::Str(a), Value::Str(b)) => Ok(Value::Bool(a > b)),
                (l, r) => Err(format!("Cannot compare {:?} and {:?}", l, r)),
            },
            BinOp::LtEq => match (left, right) {
                (Value::Int(a), Value::Int(b)) => Ok(Value::Bool(a <= b)),
                (Value::Float(a), Value::Float(b)) => Ok(Value::Bool(a <= b)),
                (Value::Float(a), Value::Int(b)) => Ok(Value::Bool(a <= b as f64)),
                (Value::Int(a), Value::Float(b)) => Ok(Value::Bool((a as f64) <= b)),
                (l, r) => Err(format!("Cannot compare {:?} and {:?}", l, r)),
            },
            BinOp::GtEq => match (left, right) {
                (Value::Int(a), Value::Int(b)) => Ok(Value::Bool(a >= b)),
                (Value::Float(a), Value::Float(b)) => Ok(Value::Bool(a >= b)),
                (Value::Float(a), Value::Int(b)) => Ok(Value::Bool(a >= b as f64)),
                (Value::Int(a), Value::Float(b)) => Ok(Value::Bool((a as f64) >= b)),
                (l, r) => Err(format!("Cannot compare {:?} and {:?}", l, r)),
            },
            BinOp::And => {
                let lb = left.is_truthy();
                let rb = right.is_truthy();
                Ok(Value::Bool(lb && rb))
            }
            BinOp::Or => {
                let lb = left.is_truthy();
                let rb = right.is_truthy();
                Ok(Value::Bool(lb || rb))
            }
        }
    }
}
