use move_binary_format::{
    access::{ModuleAccess, ScriptAccess},
    file_format::{Bytecode, CompiledModule, CompiledScript, SignatureToken},
};
use crate::models::{AccessType, ResourceKey, TransactionAccessSet};

pub struct ModuleXRayEngine<'a> {
    module: &'a CompiledModule,
}

impl<'a> ModuleXRayEngine<'a> {
    pub fn new(module: &'a CompiledModule) -> Self {
        Self { module }
    }

    pub fn analyze_functions(&self) -> Vec<TransactionAccessSet> {
        let mut results = Vec::new();

        for func_def in self.module.function_defs() {
            let mut reads = std::collections::HashSet::new();
            let mut writes = std::collections::HashSet::new();
            let code = match &func_def.code {
                Some(code) => &code.code,
                None => continue,
            };

            for instr in code {
                match instr {
                    Bytecode::ImmBorrowGlobal(idx) | Bytecode::Exists(idx) => {
                        if let Some(rk) = self.resolve_struct_handle(*idx) {
                            reads.insert(rk);
                        }
                    }
                    Bytecode::MutBorrowGlobal(idx) | Bytecode::MoveTo(idx) | Bytecode::MoveFrom(idx) => {
                        if let Some(rk) = self.resolve_struct_handle(*idx) {
                            writes.insert(rk);
                        }
                    }
                    Bytecode::Call(idx) => {
                        let f_handle = self.module.function_handle_at(*idx);
                        let m_handle = self.module.module_handle_at(f_handle.module);
                        let m_addr = self.module.address_identifier_at(m_handle.address);
                        let m_name = self.module.identifier_at(m_handle.name).to_string();
                        let f_name = self.module.identifier_at(f_handle.name).to_string();

                        if m_addr.to_hex_literal() == "0x1" && m_name == "table" {
                            if f_name == "borrow" || f_name == "contains" {
                                reads.insert(self.create_table_resource("TableRead<Unknown>"));
                            } else if f_name == "borrow_mut" || f_name == "add" || f_name == "remove" {
                                writes.insert(self.create_table_resource("TableWrite<Unknown>"));
                            }
                        }
                    }
                    Bytecode::CallGeneric(idx) => {
                        let inst = self.module.function_instantiation_at(*idx);
                        let f_handle = self.module.function_handle_at(inst.handle);
                        let m_handle = self.module.module_handle_at(f_handle.module);
                        let m_addr = self.module.address_identifier_at(m_handle.address);
                        let m_name = self.module.identifier_at(m_handle.name).to_string();
                        let f_name = self.module.identifier_at(f_handle.name).to_string();

                        if m_addr.to_hex_literal() == "0x1" && m_name == "table" {
                            let sig = self.module.signature_at(inst.type_parameters);
                            let type_args_str = self.format_signature_tokens(&sig.0);
                            
                            if f_name == "borrow" || f_name == "contains" {
                                reads.insert(self.create_table_resource(&format!("TableRead<{}>", type_args_str)));
                            } else if f_name == "borrow_mut" || f_name == "add" || f_name == "remove" {
                                writes.insert(self.create_table_resource(&format!("TableWrite<{}>", type_args_str)));
                            }
                        }
                    }
                    _ => {}
                }
            }
            let f_handle = self.module.function_handle_at(func_def.function);
            let f_name = self.module.identifier_at(f_handle.name).to_string();

            results.push(TransactionAccessSet {
                script_name: format!("{}::{}", self.module.identifier_at(self.module.self_handle().name), f_name),
                reads: reads.into_iter().collect(),
                writes: writes.into_iter().collect(),
            });
        }

        results
    }

    fn resolve_struct_handle(&self, idx: move_binary_format::file_format::StructDefinitionIndex) -> Option<ResourceKey> {
        let struct_def = self.module.struct_def_at(idx);
        let handle = self.module.struct_handle_at(struct_def.struct_handle);
        let m_handle = self.module.module_handle_at(handle.module);
        
        Some(ResourceKey {
            address: self.module.address_identifier_at(m_handle.address).to_hex_literal(),
            module: self.module.identifier_at(m_handle.name).to_string(),
            struct_name: self.module.identifier_at(handle.name).to_string(),
            access_type: AccessType::GlobalResource,
        })
    }

    fn create_table_resource(&self, type_name: &str) -> ResourceKey {
        ResourceKey {
            address: "0x1".to_string(),
            module: "table".to_string(),
            struct_name: type_name.to_string(),
            access_type: AccessType::TableKey,
        }
    }

    fn format_signature_tokens(&self, toks: &[SignatureToken]) -> String {
        toks.iter().map(|tok| self.format_signature_token(tok)).collect::<Vec<_>>().join(", ")
    }

    fn format_signature_token(&self, tok: &SignatureToken) -> String {
        match tok {
            SignatureToken::Struct(sh_idx) => {
                let handle = self.module.struct_handle_at(*sh_idx);
                let m_handle = self.module.module_handle_at(handle.module);
                let address = self.module.address_identifier_at(m_handle.address).to_hex_literal();
                let module = self.module.identifier_at(m_handle.name).to_string();
                let name = self.module.identifier_at(handle.name).to_string();
                format!("{}::{}::{}", address, module, name)
            }
            SignatureToken::StructInstantiation(sh_idx, type_args) => {
                let handle = self.module.struct_handle_at(*sh_idx);
                let m_handle = self.module.module_handle_at(handle.module);
                let address = self.module.address_identifier_at(m_handle.address).to_hex_literal();
                let module = self.module.identifier_at(m_handle.name).to_string();
                let name = self.module.identifier_at(handle.name).to_string();
                let args_str = self.format_signature_tokens(type_args);
                format!("{}::{}::{}<{}>", address, module, name, args_str)
            }
            SignatureToken::U8 => "u8".to_string(),
            SignatureToken::U64 => "u64".to_string(),
            SignatureToken::U128 => "u128".to_string(),
            SignatureToken::U16 => "u16".to_string(),
            SignatureToken::U32 => "u32".to_string(),
            SignatureToken::U256 => "u256".to_string(),
            SignatureToken::Bool => "bool".to_string(),
            SignatureToken::Address => "address".to_string(),
            SignatureToken::Signer => "signer".to_string(),
            SignatureToken::TypeParameter(idx) => format!("T{}", idx),
            SignatureToken::Vector(inner) => format!("vector<{}>", self.format_signature_token(inner)),
            SignatureToken::Reference(inner) => format!("&{}", self.format_signature_token(inner)),
            SignatureToken::MutableReference(inner) => format!("&mut {}", self.format_signature_token(inner)),
            _ => "<Unknown>".to_string(),
        }
    }
}

pub struct ScriptXRayEngine<'a> {
    script: &'a CompiledScript,
}

impl<'a> ScriptXRayEngine<'a> {
    pub fn new(script: &'a CompiledScript) -> Self {
        Self { script }
    }

    pub fn analyze(&self) -> TransactionAccessSet {
        let mut reads = std::collections::HashSet::new();
        let mut writes = std::collections::HashSet::new();

        let code = &self.script.code().code;

        for instr in code {
            match instr {
                Bytecode::Call(idx) => {
                    let f_handle = self.script.function_handle_at(*idx);
                    let m_handle = self.script.module_handle_at(f_handle.module);
                    let m_addr = self.script.address_identifier_at(m_handle.address);
                    let m_name = self.script.identifier_at(m_handle.name).to_string();
                    let f_name = self.script.identifier_at(f_handle.name).to_string();

                    if m_addr.to_hex_literal() == "0x1" && m_name == "table" {
                        if f_name == "borrow" || f_name == "contains" {
                            reads.insert(self.create_table_resource("TableRead<Unknown>"));
                        } else if f_name == "borrow_mut" || f_name == "add" || f_name == "remove" {
                            writes.insert(self.create_table_resource("TableWrite<Unknown>"));
                        }
                    }
                }
                Bytecode::CallGeneric(idx) => {
                    let inst = self.script.function_instantiation_at(*idx);
                    let f_handle = self.script.function_handle_at(inst.handle);
                    let m_handle = self.script.module_handle_at(f_handle.module);
                    let m_addr = self.script.address_identifier_at(m_handle.address);
                    let m_name = self.script.identifier_at(m_handle.name).to_string();
                    let f_name = self.script.identifier_at(f_handle.name).to_string();

                    if m_addr.to_hex_literal() == "0x1" && m_name == "table" {
                        let sig = self.script.signature_at(inst.type_parameters);
                        let type_args_str = self.format_signature_tokens(&sig.0);
                        
                        if f_name == "borrow" || f_name == "contains" {
                            reads.insert(self.create_table_resource(&format!("TableRead<{}>", type_args_str)));
                        } else if f_name == "borrow_mut" || f_name == "add" || f_name == "remove" {
                            writes.insert(self.create_table_resource(&format!("TableWrite<{}>", type_args_str)));
                        }
                    }
                }
                _ => {}
            }
        }

        TransactionAccessSet {
            script_name: "compiled_script".to_string(),
            reads: reads.into_iter().collect(),
            writes: writes.into_iter().collect(),
        }
    }

    fn create_table_resource(&self, type_name: &str) -> ResourceKey {
        ResourceKey {
            address: "0x1".to_string(),
            module: "table".to_string(),
            struct_name: type_name.to_string(),
            access_type: AccessType::TableKey,
        }
    }

    fn format_signature_tokens(&self, toks: &[SignatureToken]) -> String {
        toks.iter().map(|tok| self.format_signature_token(tok)).collect::<Vec<_>>().join(", ")
    }

    fn format_signature_token(&self, tok: &SignatureToken) -> String {
        match tok {
            SignatureToken::Struct(sh_idx) => {
                let handle = self.script.struct_handle_at(*sh_idx);
                let m_handle = self.script.module_handle_at(handle.module);
                let address = self.script.address_identifier_at(m_handle.address).to_hex_literal();
                let module = self.script.identifier_at(m_handle.name).to_string();
                let name = self.script.identifier_at(handle.name).to_string();
                format!("{}::{}::{}", address, module, name)
            }
            SignatureToken::StructInstantiation(sh_idx, type_args) => {
                let handle = self.script.struct_handle_at(*sh_idx);
                let m_handle = self.script.module_handle_at(handle.module);
                let address = self.script.address_identifier_at(m_handle.address).to_hex_literal();
                let module = self.script.identifier_at(m_handle.name).to_string();
                let name = self.script.identifier_at(handle.name).to_string();
                let args_str = self.format_signature_tokens(type_args);
                format!("{}::{}::{}<{}>", address, module, name, args_str)
            }
            SignatureToken::U8 => "u8".to_string(),
            SignatureToken::U64 => "u64".to_string(),
            SignatureToken::U128 => "u128".to_string(),
            SignatureToken::U16 => "u16".to_string(),
            SignatureToken::U32 => "u32".to_string(),
            SignatureToken::U256 => "u256".to_string(),
            SignatureToken::Bool => "bool".to_string(),
            SignatureToken::Address => "address".to_string(),
            SignatureToken::Signer => "signer".to_string(),
            SignatureToken::TypeParameter(idx) => format!("T{}", idx),
            SignatureToken::Vector(inner) => format!("vector<{}>", self.format_signature_token(inner)),
            SignatureToken::Reference(inner) => format!("&{}", self.format_signature_token(inner)),
            SignatureToken::MutableReference(inner) => format!("&mut {}", self.format_signature_token(inner)),
            _ => "<Unknown>".to_string(),
        }
    }
}
