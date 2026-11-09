// European Union Public License version 1.2
// Copyright © 2023 Rick Beerendonk

// Keywords in Rust (edition 2024)
// https://doc.rust-lang.org/reference/keywords.html

// Strict keywords (can only be used as keywords)
// as          async       await       break       const
// continue    crate       dyn         else        enum
// extern      false       fn          for         if
// impl        in          let         loop        match
// mod         move        mut         pub         ref
// return      self        Self        static      struct
// super       trait       true        type        unsafe
// use         where       while

// Reserved keywords (not used yet, reserved for future use)
// abstract    become      box         do          final
// gen         macro       override    priv        try
// typeof      unsized     virtual     yield

// Weak keywords (only special in certain contexts)
// 'static     macro_rules raw         safe        union

// Prefix the keyword with `r#` to use it as an identifier.
fn r#match() -> &'static str {
    "r#match"
}

fn main() {
    println!("{}", r#match()); // r#match
}
