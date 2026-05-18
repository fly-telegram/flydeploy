/*
    dMMMMMP dMP    dMP dMP dMMMMb  dMMMMMP dMMMMb  dMP    .aMMMb  dMP dMP 
   dMP     dMP    dMP.dMP dMP VMP dMP     dMP.dMP dMP    dMP"dMP dMP.dMP  
  dMMMP   dMP     VMMMMP dMP dMP dMMMP   dMMMMP" dMP    dMP dMP  VMMMMP   
 dMP     dMP    dA .dMP dMP.aMP dMP     dMP     dMP    dMP.aMP dA .dMP    
dMP     dMMMMMP VMMMP" dMMMMP" dMMMMMP dMP     dMMMMMP VMMMP"  VMMMP"     
*/

use anyhow::Result;
use clap::{Parser, Subcommand};

mod commands;
mod models;
mod builder;
mod logs;
mod templates;

#[derive(Parser)]
#[command(name = "fl")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    New {
        name: String,
        #[arg(long, default_value = "")]
        desc: String,
        #[arg(long, default_value = "1.0.0")]
        ver: String,
        #[arg(long, default_value = "fly-telegram")]
        author: String,
        #[arg(long, default_value = "https://t.me/fly_ub")]
        link: String,
        #[arg(long, default_value = "AGPL-3.0")]
        license: String,
        #[arg(short, long, default_value = ".")]
        out: String,
    },
    Edit {
        #[arg(default_value = ".")]
        path: String,
        #[arg(long, default_value = "")]
        name: String,
        #[arg(long, default_value = "")]
        desc: String,
        #[arg(long, default_value = "")]
        ver: String,
        #[arg(long, default_value = "")]
        author: String,
        #[arg(long, default_value = "")]
        link: String,
        #[arg(long, default_value = "")]
        license: String,
    },
    Info {
        #[arg(default_value = ".")]
        path: String,
    },
}

fn main() -> Result<()> {
    let logo: &str = r#"

    dMMMMMP dMP    dMP dMP dMMMMb  dMMMMMP dMMMMb  dMP    .aMMMb  dMP dMP 
   dMP     dMP    dMP.dMP dMP VMP dMP     dMP.dMP dMP    dMP"dMP dMP.dMP  
  dMMMP   dMP     VMMMMP dMP dMP dMMMP   dMMMMP" dMP    dMP dMP  VMMMMP   
 dMP     dMP    dA .dMP dMP.aMP dMP     dMP     dMP    dMP.aMP dA .dMP    
dMP     dMMMMMP VMMMP" dMMMMP" dMMMMMP dMP     dMMMMMP VMMMP"  VMMMP"     

    "#;
    println!("{}", logo);

    let c = Cli::parse();
    match c.cmd {
        Cmd::New { name, desc, ver, author, link, license, out } => {
            let d = if desc.is_empty() { format!("Fly-Telegram {} Module", name) } else { desc };
            commands::new(&name, &d, &ver, &author, &link, &license, &out)
        }
        Cmd::Edit { path, name, desc, ver, author, link, license } => {
            commands::edit(&name, &desc, &ver, &author, &link, &license, &path)
        }
        Cmd::Info { path } => commands::info(&path),
    }
}
