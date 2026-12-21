use convertor_model::client_profile::{SurgeCodecError, SurgeProfile};

fn main() -> Result<(), SurgeCodecError> {
    let surge_profile = SurgeProfile::decode(include_str!(
        "/Users/bppleman/Library/Mobile Documents/iCloud~com~nssurge~inc/Documents/surge/surge.conf"
    ))?;
    println!("{:?}", surge_profile);
    Ok(())
}
