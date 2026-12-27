//! A dataset as a client writes it.

use crate::model::{
    Change,
    Dataset,
    DatasetName,
    DatasetType,
    DraftError,
    Extra,
    LicenseId,
    List,
    OrganizationRef,
    OtherFields,
    RecordKey,
    RefusedName,
    State,
    TagDraft,
    Unchecked,
    Visibility,
};

drafts! {
    /// A dataset to create, or to replace an existing one with.
    ///
    /// Only the name is required, though most sites also want an organization. If you leave something out, the dataset
    /// won't have it, except for what [`visibility`](DatasetDraftBuilder::visibility) says. Resources aren't part of
    /// the draft: you give them to `package_create` and `package_update` separately, because an update has to say what
    /// becomes of the ones the dataset already has.
    ///
    /// ```
    /// use ckan::model::DatasetDraft;
    ///
    /// let draft = DatasetDraft::builder()
    ///     .name("air-quality-2025")
    ///     .title("Air quality 2025")
    ///     .owner_org("environment-agency")
    ///     .tags(["air", "water quality"])
    ///     .extras([("frequency", "monthly")])
    ///     .build()?;
    /// assert_eq!(
    ///     serde_json::to_value(&draft)?["tags"][1]["name"],
    ///     "water quality"
    /// );
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// A [`Dataset`] converts into a draft that keeps what a client can set, and [`with`](Self::with) makes changes to
    /// it:
    ///
    /// ```
    /// use ckan::model::{Dataset, DatasetChanges, DatasetDraft, DraftError};
    ///
    /// /// Next year's dataset, started from this year's, with its tags and its plugin fields.
    /// fn next_year(current: Dataset) -> Result<DatasetDraft, DraftError> {
    ///     let changes = DatasetChanges::builder()
    ///         .name("air-quality-2026")
    ///         .title("Air quality 2026")
    ///         .build()?;
    ///     Ok(DatasetDraft::from(current).with(changes))
    /// }
    /// # let _ = next_year;
    /// ```
    ///
    /// The draft names the organization and the groups by their ids, which another site doesn't have. It leaves out the
    /// dataset's id, its resources and its relationships.
    ///
    /// A dataset inside a group or an organization is a [`GroupedDataset`](crate::model::GroupedDataset), and you can't
    /// turn that into a draft, because CKAN 2.10 returns it there without its lists.
    ///
    /// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
    #[builder(finish_fn(name = finish, vis = ""))]
    DatasetDraft,
    /// What a patch changes in a dataset. Anything you don't set stays as it is.
    ///
    /// ```
    /// use ckan::model::{Change, DatasetChanges};
    ///
    /// let changes = DatasetChanges::builder()
    ///     .title("Air quality 2025")
    ///     .version(Change::Clear)
    ///     .tags(["air"])
    ///     .build()?;
    /// assert_eq!(
    ///     serde_json::to_string(&changes)?,
    ///     r#"{"title":"Air quality 2025","version":"","tags":[{"name":"air"}]}"#
    /// );
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
    #[builder(finish_fn(name = finish, vis = ""))]
    DatasetChanges,
    names {
        /// The name, which the dataset's address on the site ends with. No other dataset on the site may have the same
        /// one.
        name: DatasetName,
    }
    values {
        /// The title. A dataset without one shows its name.
        title: String,
        /// The description, in Markdown.
        notes: String,
        /// The address of the dataset's source. CKAN takes any text.
        url: String,
        /// The version of the data, at most 100 characters long.
        version: String,
        /// The author's name.
        author: String,
        /// The author's e-mail address, which CKAN checks.
        author_email: String,
        /// The maintainer's name.
        maintainer: String,
        /// The maintainer's e-mail address, which CKAN checks.
        maintainer_email: String,
        /// The license, by its id.
        license_id: LicenseId,
    }
    settings {
        /// Who may see the dataset, everyone by default. An update that doesn't set this leaves it as it is. Only a
        /// dataset that belongs to an organization can be private.
        #[serde(rename = "private")]
        visibility: Visibility,
        /// The state, active by default.
        state: State,
        /// The type: `dataset`, unless a plugin of the site defines others. CKAN keeps the type a dataset was created
        /// with, and silently ignores a different one in an update or a patch.
        #[builder(into)]
        #[serde(rename = "type")]
        dataset_type: DatasetType,
        /// The organization the dataset belongs to, by id or name.
        #[builder(into)]
        owner_org: OrganizationRef,
        /// Data that a plugin keeps with the dataset, by plugin name. Only a sysadmin can write it, and CKAN silently
        /// ignores it from anyone else.
        plugin_data: OtherFields,
    }
    lists {
        /// The tags. A plain text is the name of a free tag.
        tags: TagDraft,
        /// The groups the dataset belongs to. CKAN silently leaves out any group it doesn't find.
        groups: RecordKey,
        /// Extra fields, each a key with some text. A site takes them without having to define them.
        extras: Extra,
    }
}

/// Returns the names in a draft that were refused.
fn refused<'d>(name: Option<&'d Unchecked<DatasetName>>, tags: Option<&'d List<TagDraft>>) -> impl Iterator<Item = &'d RefusedName> {
    let tags = tags.into_iter().flat_map(List::as_slice).filter_map(TagDraft::refused);
    name.and_then(Unchecked::refused).into_iter().chain(tags)
}

// No derive can leave out what only the site writes.
impl From<Dataset> for DatasetDraft {
    fn from(dataset: Dataset) -> DatasetDraft {
        DatasetDraft {
            name: dataset.name.into(),
            title: dataset.title.map(Change::Set),
            notes: dataset.notes.map(Change::Set),
            url: dataset.url.map(Change::Set),
            version: dataset.version.map(Change::Set),
            author: dataset.author.map(Change::Set),
            author_email: dataset.author_email.map(Change::Set),
            maintainer: dataset.maintainer.map(Change::Set),
            maintainer_email: dataset.maintainer_email.map(Change::Set),
            license_id: dataset.license_id.map(Change::Set),
            visibility: Some(dataset.visibility),
            state: dataset.state,
            dataset_type: Some(dataset.dataset_type),
            owner_org: dataset.owner_org.map(OrganizationRef::from),
            plugin_data: dataset.plugin_data,
            tags: List::from(dataset.tags),
            groups: List::from(dataset.groups.into_iter().map(|group| group.id)),
            extras: List::from(dataset.extras.into_iter().map(|extra| (extra.key, extra.value))),
            other: dataset.other,
        }
    }
}

impl<S: dataset_draft_builder::State> DatasetDraftBuilder<S> {
    /// Checks the names and builds the draft.
    ///
    /// # Errors
    ///
    /// Returns [`DraftError`] with every name CKAN would refuse, both the dataset's and its tags'.
    pub fn build(self) -> Result<DatasetDraft, DraftError>
    where
        S: dataset_draft_builder::IsComplete,
    {
        let draft = self.finish();
        DraftError::unless_none(refused(Some(&draft.name), Some(&draft.tags)))?;
        Ok(draft)
    }
}

impl<S: dataset_changes_builder::State> DatasetChangesBuilder<S> {
    /// Checks the names and builds the changes.
    ///
    /// # Errors
    ///
    /// Returns [`DraftError`] with every name CKAN would refuse, both the dataset's and its tags'.
    pub fn build(self) -> Result<DatasetChanges, DraftError>
    where
        S: dataset_changes_builder::IsComplete,
    {
        let changes = self.finish();
        DraftError::unless_none(refused(changes.name.as_ref(), changes.tags.as_ref()))?;
        Ok(changes)
    }
}

#[cfg(test)]
mod tests {
    use crate::model::{Dataset, DatasetChanges, DatasetDraft, RawJson};
    use serde_json::{Value, json};

    /// A dataset as a site returns it, with a title in several languages and a plugin field.
    const DATASET: &str = r#"{"id":"a1b2","name":"air","title":{"en":"Air"},"notes":"Hourly means.","url":null,"version":null,"author":null,
            "author_email":null,"maintainer":null,"maintainer_email":null,"license_id":"cc-by","license_title":"CC BY","isopen":true,
            "private":true,"state":"active","type":"dataset","owner_org":"c3d4","organization":null,"creator_user_id":"e5f6",
            "metadata_created":"2025-01-01T00:00:00","metadata_modified":"2025-01-02T00:00:00","num_resources":0,"num_tags":2,
            "resources":[],"tags":[{"id":"t1","name":"air","display_name":"air","state":"active","vocabulary_id":null},
            {"id":"t2","name":"alpine","display_name":"alpine","state":"active","vocabulary_id":"v1"}],
            "groups":[{"id":"g1","name":"environment","title":"Environment","display_name":"Environment","description":"",
            "image_display_url":""}],"extras":[{"key":"frequency","value":"hourly"}],"relationships_as_subject":[],
            "relationships_as_object":[],"theme":"air"}"#;

    /// Reads `text` as a dataset that a site returned.
    fn read(text: &str) -> Dataset {
        text.parse::<RawJson>().unwrap().read_exactly().unwrap()
    }

    fn dataset() -> Dataset {
        read(DATASET)
    }

    /// A draft as the crate sends it.
    fn sent(draft: &DatasetDraft) -> Value {
        serde_json::from_str(&RawJson::try_new(draft).unwrap().to_string()).unwrap()
    }

    #[test]
    fn a_dataset_makes_a_draft_with_what_a_client_can_set_of_it() {
        assert_eq!(
            sent(&DatasetDraft::from(dataset())),
            json!({
                "name": "air", "notes": "Hourly means.", "license_id": "cc-by", "private": true, "state": "active", "type": "dataset",
                "owner_org": "c3d4", "tags": [{ "name": "air" }, { "name": "alpine", "vocabulary_id": "v1" }],
                "groups": [{ "id": "g1" }], "extras": [{ "key": "frequency", "value": "hourly" }], "title": { "en": "Air" },
                "theme": "air",
            })
        );
    }

    #[test]
    fn a_draft_of_a_dataset_takes_changes_and_a_name_that_no_caller_could_write() {
        let mut odd = dataset();
        odd.name = serde_json::from_str(r#""Air 2025""#).unwrap();
        let changes = DatasetChanges::builder().notes("Daily means.").groups(["water"]).build().unwrap();
        let written = sent(&DatasetDraft::from(odd).with(changes));
        assert_eq!(
            (&written["name"], &written["notes"], &written["groups"]),
            (&json!("Air 2025"), &json!("Daily means."), &json!([{ "name": "water" }]))
        );
    }

    #[test]
    fn a_whole_dataset_that_a_portal_returns_without_extras_makes_a_draft_that_has_none() {
        let extras = r#""extras":[{"key":"frequency","value":"hourly"}],"#;
        assert!(DATASET.contains(extras));
        let written = sent(&DatasetDraft::from(read(&DATASET.replace(extras, ""))));
        assert_eq!((&written["extras"], &written["theme"]), (&json!([]), &json!("air")));
    }
}
