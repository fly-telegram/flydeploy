/*
    dMMMMMP dMP    dMP dMP dMMMMb  dMMMMMP dMMMMb  dMP    .aMMMb  dMP dMP 
   dMP     dMP    dMP.dMP dMP VMP dMP     dMP.dMP dMP    dMP"dMP dMP.dMP  
  dMMMP   dMP     VMMMMP dMP dMP dMMMP   dMMMMP" dMP    dMP dMP  VMMMMP   
 dMP     dMP    dA .dMP dMP.aMP dMP     dMP     dMP    dMP.aMP dA .dMP    
dMP     dMMMMMP VMMMP" dMMMMP" dMMMMMP dMP     dMMMMMP VMMMP"  VMMMP"     
*/

use anyhow::{Result};
use std::fs;
use std::path::{Path, PathBuf};
use crate::models::Meta;
use crate::logs;
use crate::templates;

pub fn create(base: &Path, m: &Meta) -> Result<PathBuf> {
    let dir = base.join(&m.name);
    let src = dir.join("src");
    fs::create_dir_all(&src)?;
    logs::new(&format!("{}/", dir.display()));
    logs::new(&format!("{}/", src.display()));

    let mp = dir.join("meta.json");
    fs::write(&mp, serde_json::to_string_pretty(m)?)?;
    logs::new(&mp.display().to_string());

    let tmpl = templates::MOD_FILE;
    let main = src.join("main.py");
    fs::write(&main, tmpl)?;
    logs::new(&main.display().to_string());

    Ok(dir)
}

pub fn load(base: &Path) -> Result<Meta> {
    let p = base.join("meta.json");
    if !p.exists() {
        logs::err(&format!("no meta.json in '{}'", p.display()));
        anyhow::bail!("missing meta.json");
    }
    let s = fs::read_to_string(&p)?;
    Ok(serde_json::from_str(&s)?)
}

pub fn save(base: &Path, m: &Meta) -> Result<()> {
    let p = base.join("meta.json");
    fs::write(&p, serde_json::to_string_pretty(m)?)?;
    Ok(())
}
