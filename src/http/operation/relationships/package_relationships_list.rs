//! `package_relationships_list`: the relationships of a dataset.

use crate::model::{DatasetRef, Relationship, RelationshipType};

operation! {
    /// Lists a dataset's relationships, each described from that dataset.
    ///
    /// Calls the `package_relationships_list` action. If you ask for one type and there is none, CKAN answers with a
    /// `NotFound` error instead of an empty list.
    ///
    /// ```
    /// use ckan::{http::operation::PackageRelationshipsList, model::RelationshipType};
    ///
    /// let list = PackageRelationshipsList::builder("air-quality-2025")
    ///     .rel(RelationshipType::DependsOn)
    ///     .build();
    /// # let _ = list;
    /// ```
    PackageRelationshipsList, PackageRelationshipsListBuilder: "package_relationships_list" -> Vec<Relationship>;
    start {
        /// The dataset.
        id: DatasetRef,
    }
    optional {
        /// Only relationships with this dataset.
        #[builder(into)]
        id2: DatasetRef,
        /// Only relationships of this type.
        rel: RelationshipType,
    }
}
