//! Factory presets. `cargo test --test factory_presets` checks every preset only
//! names real params with legal values; with PRESET_OUT=dir it also writes the
//! .awkp files there (full state JSON; anything a preset doesn't mention loads
//! at its default).
use nice_plug::prelude::*;
use serde_json::{json, Map, Value};
use throw_back::TbParams;

include!("common/preset_list.rs");

fn build(params: &TbParams, over: P) -> Value {
    let map = params.param_map();
    let mut out = Map::new();
    for (id, v) in over {
        let ptr = map.iter().find(|(i, _, _)| i == id).unwrap_or_else(|| panic!("no param {id}")).1;
        let val = unsafe {
            match ptr {
                ParamPtr::FloatParam(p) => {
                    let p = &*p;
                    let n = p.preview_normalized(*v as f32);
                    assert!((p.preview_plain(n) - *v as f32).abs() < 1e-3 * (1.0 + v.abs() as f32), "{id} out of range: {v}");
                    json!({ "f32": *v as f32 })
                }
                ParamPtr::IntParam(p) => {
                    let p = &*p;
                    let n = p.preview_normalized(*v as i32);
                    assert_eq!(p.preview_plain(n), *v as i32, "{id} out of range: {v}");
                    json!({ "i32": *v as i32 })
                }
                ParamPtr::BoolParam(_) => json!({ "bool": *v != 0.0 }),
                _ => panic!("{id}: unexpected param kind"),
            }
        };
        out.insert(id.to_string(), val);
    }
    json!({ "version": env!("CARGO_PKG_VERSION"), "params": out, "fields": {} })
}

#[test]
fn factory_presets_are_valid() {
    let params = TbParams::default();
    let dir = std::env::var("PRESET_OUT").ok();
    for (name, over) in PRESETS {
        let v = build(&params, over);
        let _: nice_plug::plugin::PluginState = serde_json::from_value(v.clone()).unwrap();
        if let Some(d) = &dir {
            std::fs::create_dir_all(d).unwrap();
            std::fs::write(format!("{d}/{name}.awkp"), serde_json::to_string_pretty(&v).unwrap()).unwrap();
        }
    }
    assert!(PRESETS.len() >= 25);
}

#[test]
fn print_ids() {
    let p = TbParams::default();
    let ids: Vec<String> = p.param_map().into_iter().map(|x| x.0).collect();
    println!("IDS {}", ids.join(" "));
}
