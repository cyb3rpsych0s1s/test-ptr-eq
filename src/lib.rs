use red4ext_rs::ClassExport;
use red4ext_rs::Exportable;
use red4ext_rs::Plugin;
use red4ext_rs::ScriptClass;
use red4ext_rs::SdkEnv;
use red4ext_rs::SemVer;
use red4ext_rs::U16CStr;
use red4ext_rs::class_kind::Native;
use red4ext_rs::export_plugin_symbols;
use red4ext_rs::methods;
use red4ext_rs::static_methods;
use red4ext_rs::types::CName;
use red4ext_rs::types::IScriptable;
use red4ext_rs::types::PtrEq;
use red4ext_rs::types::Ref;
use red4ext_rs::wcstr;
use std::cell::Cell;

/// Plugin to demonstrate `PtrEq` trait.
pub struct PtrEqPlugin;

impl Plugin for PtrEqPlugin {
    const NAME: &'static U16CStr = wcstr!("ptreq");
    const AUTHOR: &'static U16CStr = wcstr!("Roms1383");
    const VERSION: SemVer = SemVer::new(0, 1, 0);

    /// Initialize plugin.
    fn on_init(_: &SdkEnv) {}

    /// Register types in [RTTI][red4ext_rs::RttiSystem].
    #[allow(clippy::transmute_ptr_to_ref, reason = "upstream lint")]
    fn exports() -> impl Exportable {
        ClassExport::<CustomClass>::builder()
            .base(IScriptable::NAME)
            .static_methods(static_methods![
                c"Create" => CustomClass::create,
                c"Dedup" => CustomClass::dedup,
            ])
            .methods(methods![
                final c"Name" => CustomClass::name,
            ])
            .build()
    }
}

#[derive(Clone, Default)]
#[repr(C)]
pub struct CustomClass {
    base: IScriptable,
    name: Cell<CName>,
}

impl AsRef<IScriptable> for CustomClass {
    fn as_ref(&self) -> &IScriptable {
        &self.base
    }
}

unsafe impl ScriptClass for CustomClass {
    type Kind = Native;
    const NAME: &'static str = "PtrEq.CustomClass";
}

impl CustomClass {
    fn name(&self) -> CName {
        self.name.get()
    }
    fn create(name: CName) -> Ref<CustomClass> {
        Ref::<Self>::new_with(|x| {
            x.name = Cell::new(name);
        })
        .unwrap_or_default()
    }
    fn dedup(references: Vec<Ref<CustomClass>>) -> Vec<Ref<CustomClass>> {
        references.iter().fold(
            Vec::<Ref<CustomClass>>::with_capacity(references.len()),
            |mut acc, x| {
                if !acc.iter().any(|y| y.clone().ptr_eq(x)) {
                    acc.push(x.clone());
                }
                acc
            },
        )
    }
}

export_plugin_symbols!(PtrEqPlugin);
