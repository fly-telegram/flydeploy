/*
    dMMMMMP dMP    dMP dMP dMMMMb  dMMMMMP dMMMMb  dMP    .aMMMb  dMP dMP 
   dMP     dMP    dMP.dMP dMP VMP dMP     dMP.dMP dMP    dMP"dMP dMP.dMP  
  dMMMP   dMP     VMMMMP dMP dMP dMMMP   dMMMMP" dMP    dMP dMP  VMMMMP   
 dMP     dMP    dA .dMP dMP.aMP dMP     dMP     dMP    dMP.aMP dA .dMP    
dMP     dMMMMMP VMMMP" dMMMMP" dMMMMMP dMP     dMMMMMP VMMMP"  VMMMP"     
*/

use anyhow::{bail, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Author {
    pub name: String,
    pub link: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Meta {
    pub name: String,
    pub desc: String,
    pub ver: String,
    pub author: Author,
    pub license: String,
}

impl Meta {
    pub fn new(name: &str, desc: &str, ver: &str, author: Author, license: &str) -> Self {
        Self {
            name: name.into(),
            desc: desc.into(),
            ver: ver.into(),
            author,
            license: license.into(),
        }
    }

    pub fn validate(&self) -> Result<()> {
        if self.name.trim().is_empty() {
            bail!("name empty");
        }
        if self.name.contains(' ') {
            bail!("name has spaces");
        }
        Ok(())
    }
}
