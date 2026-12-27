//! `package_relationship_delete`: removing a relationship between two datasets.

use crate::model::{DatasetRef, RelationshipType};

operation! {
    /// Removes a relationship between two datasets.
    ///
    /// Calls the `package_relationship_delete` action. You need to be allowed to edit both datasets.
    ///
    /// ```
    /// use ckan::{http::operation::PackageRelationshipDelete, model::RelationshipType};
    ///
    /// let call = PackageRelationshipDelete::builder()
    ///     .subject("air-quality-2025")
    ///     .relationship_type(RelationshipType::DependsOn)
    ///     .object("stations")
    ///     .build();
    /// # let _ = call;
    /// ```
    PackageRelationshipDelete, PackageRelationshipDeleteBuilder: "package_relationship_delete" -> ();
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
}
