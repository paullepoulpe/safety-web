use tsqr::oxc_host::{self, Oxc};

fn main() -> Result<(), String> {
    let engine = safety_web::engine::<Oxc>();
    let result = oxc_host::scan(&engine, "/page.ts", "document.write(value)")?;
    for finding in result.findings {
        println!("{}", finding.help);
    }
    Ok(())
}
