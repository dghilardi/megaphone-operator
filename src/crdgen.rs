use kube::CustomResourceExt;

mod model;
fn main() {
    print!("{}", serde_saphyr::to_string(&model::spec::Megaphone::crd()).unwrap())
}

#[cfg(test)]
mod tests {
    use super::*;
    use k8s_openapi::apiextensions_apiserver::pkg::apis::apiextensions::v1::CustomResourceDefinition;

    #[test]
    fn checked_in_crd_matches_generated_crd() {
        let checked_in: CustomResourceDefinition =
            serde_saphyr::from_str(include_str!("../kube/megaphone-crd.yml")).unwrap();
        assert_eq!(checked_in, model::spec::Megaphone::crd());
    }
}
