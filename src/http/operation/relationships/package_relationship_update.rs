//! `package_relationship_update`: changing a relationship's comment.

use crate::model::{DatasetRef, Relationship, RelationshipType};

operation! {
    /// Changes a relationship's comment.
    ///
    /// Calls the `package_relationship_update` action. You need to be allowed to edit both datasets.
    ///
    /// On every release, CKAN saves a comment that differs from the current one and **then answers with an `Internal`
    /// error**. `package_relationships_list` shows that the comment was saved. If the comment is the same, the call
    /// succeeds.
    ///
    /// ```
    /// use ckan::{http::operation::PackageRelationshipUpdate, model::RelationshipType};
    ///
    /// let call = PackageRelationshipUpdate::builder()
    ///     .subject("air-quality-2025")
    ///     .relationship_type(RelationshipType::DependsOn)
    ///     .object("stations")
    ///     .comment("Uses its positions")
    ///     .build();
    /// # let _ = call;
    /// ```
    PackageRelationshipUpdate, PackageRelationshipUpdateBuilder: "package_relationship_update" -> Relationship;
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
        /// The new comment. If you leave it out, the relationship loses the one it has.
        #[builder(into)]
        comment: String,
    }
}
