#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-3.0-or-later
//! sigmaos-identity — OS/machine identity CLI.
//!
//! Usage:
//!   sigmaos-identity            # pretty summary
//!   sigmaos-identity os-release # raw os-release fields
//!   sigmaos-identity machine    # DMI fields
//!   sigmaos-identity json       # full identity as JSON-ish dump
//!   sigmaos-identity check      # validate machine-id/hostname

use distribution_identity_manager as lib;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let id = lib::identity();
    match args.get(1).map(String::as_str).unwrap_or("summary") {
        "summary" | "" => {
            println!("{}", lib::summary(&id));
            if let Some(mid) = &id.machine_id {
                println!("machine-id: {mid}");
            }
            ExitCode::SUCCESS
        }
        "os-release" => match &id.os {
            Some(o) => {
                for (k, v) in &o.fields {
                    println!("{k}={v}");
                }
                ExitCode::SUCCESS
            }
            None => {
                eprintln!("no os-release found");
                ExitCode::FAILURE
            }
        },
        "machine" => {
            let m = &id.machine;
            println!("sys_vendor:      {}", m.sys_vendor);
            println!("product_name:    {}", m.product_name);
            println!("product_version: {}", m.product_version);
            println!("board_vendor:    {}", m.board_vendor);
            println!("board_name:      {}", m.board_name);
            println!("chassis_type:    {}", m.chassis_type);
            println!("bios_version:    {}", m.bios_version);
            println!("bios_date:       {}", m.bios_date);
            ExitCode::SUCCESS
        }
        "json" => {
            println!("{{");
            if let Some(o) = &id.os {
                println!("  \"os\": {{");
                for (i, (k, v)) in o.fields.iter().enumerate() {
                    let comma = if i + 1 < o.fields.len() { "," } else { "" };
                    println!("    \"{k}\": \"{v}\"{comma}");
                }
                println!("  }},");
            }
            println!("  \"hostname\": {:?},", id.hostname);
            println!("  \"machine_id\": {:?},", id.machine_id);
            let m = &id.machine;
            println!("  \"machine\": {{");
            println!("    \"sys_vendor\": \"{}\",", m.sys_vendor);
            println!("    \"product_name\": \"{}\",", m.product_name);
            println!("    \"board_name\": \"{}\"", m.board_name);
            println!("  }}");
            println!("}}");
            ExitCode::SUCCESS
        }
        "check" => {
            let mut ok = true;
            match &id.machine_id {
                Some(mid) if lib::valid_machine_id(mid) => println!("machine-id: OK ({mid})"),
                Some(mid) => {
                    println!("machine-id: INVALID ({mid})");
                    ok = false;
                }
                None => {
                    println!("machine-id: MISSING");
                    ok = false;
                }
            }
            match &id.hostname {
                Some(h) if !h.is_empty() && h.len() <= 63 => println!("hostname: OK ({h})"),
                Some(h) => {
                    println!("hostname: INVALID ({h})");
                    ok = false;
                }
                None => {
                    println!("hostname: MISSING");
                    ok = false;
                }
            }
            if ok {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        _ => {
            eprintln!("usage: sigmaos-identity [summary|os-release|machine|json|check]");
            ExitCode::from(2)
        }
    }
}
