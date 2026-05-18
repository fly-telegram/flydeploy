/*
    dMMMMMP dMP    dMP dMP dMMMMb  dMMMMMP dMMMMb  dMP    .aMMMb  dMP dMP 
   dMP     dMP    dMP.dMP dMP VMP dMP     dMP.dMP dMP    dMP"dMP dMP.dMP  
  dMMMP   dMP     VMMMMP dMP dMP dMMMP   dMMMMP" dMP    dMP dMP  VMMMMP   
 dMP     dMP    dA .dMP dMP.aMP dMP     dMP     dMP    dMP.aMP dA .dMP    
dMP     dMMMMMP VMMMP" dMMMMP" dMMMMMP dMP     dMMMMMP VMMMP"  VMMMP"     
*/

use anyhow::Result;
use std::path::Path;
use crate::models::{Author, Meta};
use crate::builder;
use crate::logs;

pub fn new(name: &str, desc: &str, ver: &str, author: &str, link: &str, license: &str, out: &str) -> Result<()> {
    let a = Author { name: author.into(), link: link.into() };
    let m = Meta::new(name, desc, ver, a, license);
    m.validate()?;
    let dir = builder::create(Path::new(out), &m)?;
    logs::new(&format!("{} created", dir.display()));
    Ok(())
}

pub fn edit(name: &str, desc: &str, ver: &str, author: &str, link: &str, license: &str, path: &str) -> Result<()> {
    let mut m = builder::load(Path::new(path))?;
    if !name.is_empty() { m.name = name.into(); }
    if !desc.is_empty() { m.desc = desc.into(); }
    if !ver.is_empty() { m.ver = ver.into(); }
    if !author.is_empty() { m.author.name = author.into(); }
    if !link.is_empty() { m.author.link = link.into(); }
    if !license.is_empty() { m.license = license.into(); }
    m.validate()?;
    builder::save(Path::new(path), &m)?;
    logs::new("saved");
    logs::view(&m);
    Ok(())
}

pub fn info(path: &str) -> Result<()> {
    let m = builder::load(Path::new(path))?;
    logs::view(&m);
    Ok(())
}
