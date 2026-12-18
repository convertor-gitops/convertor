use convertor_model::client_profile::SurgeProfile;

fn main() {
    let surge_profile = SurgeProfile::decode(include_str!(
        "/Users/bppleman/Library/Mobile Documents/iCloud~com~nssurge~inc/Documents/surge/surge.conf"
    ))
    .unwrap();
    println!("{:?}", surge_profile);
}
