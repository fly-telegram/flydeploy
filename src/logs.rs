/*
    dMMMMMP dMP    dMP dMP dMMMMb  dMMMMMP dMMMMb  dMP    .aMMMb  dMP dMP 
   dMP     dMP    dMP.dMP dMP VMP dMP     dMP.dMP dMP    dMP"dMP dMP.dMP  
  dMMMP   dMP     VMMMMP dMP dMP dMMMP   dMMMMP" dMP    dMP dMP  VMMMMP   
 dMP     dMP    dA .dMP dMP.aMP dMP     dMP     dMP    dMP.aMP dA .dMP    
dMP     dMMMMMP VMMMP" dMMMMP" dMMMMMP dMP     dMMMMMP VMMMP"  VMMMP"     
*/

use colored::Colorize;
use crate::models::Meta;

pub fn new(msg: &str) {
    println!("  [NEW] {}", msg.green().bold());
}

pub fn err(msg: &str) {
    println!("  [ERR] {}", msg.red().bold());
}

pub fn view(m: &Meta) {
    println!("  Name:    {}", m.name.cyan());
    println!("  Desc:    {}", m.desc);
    println!("  Ver:     {}", m.ver.magenta());
    println!("  Author:  {} ({})", m.author.name, m.author.link);
    println!("  License: {}", m.license);
    println!();
}
