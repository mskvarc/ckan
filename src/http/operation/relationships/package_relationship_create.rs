//! `package_relationship_create`: a relationship between two datasets.

use crate::model::{DatasetRef, Relationship, RelationshipType};

operation! {
    /// Relates one dataset to another.
    ///
    /// Calls the `package_relationship_create` action. You need to be allowed to edit both datasets.
    ///
    /// CKAN doesn't update its search index here, on any release, and most calls that change a dataset start from that
    /// index. So `package_show` doesn't show the relationship, and the next `package_patch` of either dataset **removes
    /// it**. So do `package_revise`, `package_resource_reorder` and every call that creates, changes or deletes a
    /// resource of either one. Create your relationships after all of those, and read them with
    /// `package_relationships_list`.
    ///
    /// On CKAN 2.10 and 2.11, a `package_update` keeps the relationship and brings it into the index, so it's safe from
    /// then on. On CKAN 2.12.2, a `package_update` of a dataset with a relationship fails and changes nothing.
    ///
    /// If the two datasets had this relationship before, or have it with another comment, CKAN saves it and **then
    /// answers with an `Internal` error**, on every release.
    ///
    /// ```
    /// use ckan::{http::operation::PackageRelationshipCreate, model::RelationshipType};
    ///
    /// let call = PackageRelationshipCreate::builder()
    ///     .subject("air-quality-2025")
    ///     .relationship_type(RelationshipType::DependsOn)
    ///     .object("stations")
    ///     .comment("Uses its positions")
    ///     .build();
    /// # let _ = call;
    /// ```
    PackageRelationshipCreate, PackageRelationshipCreateBuilder: "package_relationship_create" -> Relationship;
    required {
        /// The dataset the relationship is described from.
        #[builder(into)]
        subject: DatasetRef,
        /// How the subject relates to the object.
        #[serde(rename = "type")]
        relationship_type: RelationshipType,
        /// The other dataset.
        #[builder(into)]
        object: DatasetRef,
    }
    optional {
        /// A comment.
        #[builder(into)]
        comment: String,
    }
}
