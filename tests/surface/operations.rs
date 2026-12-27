//! The crate's operations, to compare with the action lists.

use crate::{
    administration::administration,
    coverage::Operation,
    form,
    people::people,
    plugins::plugins,
    recorded::recorded,
    release::{Release, supported},
};
use ckan::{
    http::{
        ApiEndpoint,
        SiteProfile,
        Upload,
        operation::{
            self,
            BulkUpdateDelete,
            BulkUpdatePrivate,
            BulkUpdatePublic,
            CurrentPackageListWithResources,
            DatasetPurge,
            FormatAutocomplete,
            PackageAutocomplete,
            PackageCreate,
            PackageCreateDefaultResourceViews,
            PackageDelete,
            PackageList,
            PackageOwnerOrgUpdate,
            PackagePatch,
            PackageRelationshipCreate,
            PackageRelationshipDelete,
            PackageRelationshipUpdate,
            PackageRelationshipsList,
            PackageResourceReorder,
            PackageRevise,
            PackageSearch,
            PackageShow,
            PackageUpdate,
            ResourceCreate,
            ResourceCreateDefaultResourceViews,
            ResourceDelete,
            ResourcePatch,
            ResourceSearch,
            ResourceShow,
            ResourceUpdate,
            ResourceViewClear,
            ResourceViewClearAll,
            ResourceViewCreate,
            ResourceViewDelete,
            ResourceViewList,
            ResourceViewReorder,
            ResourceViewShow,
            ResourceViewUpdate,
        },
    },
    model::{Dataset, DatasetChanges, DatasetDraft, OtherFields, RelationshipType, ResourceChanges, ResourceDraft, State, Visibility},
    query::solr::{Order, text},
};
use jiff::civil::{DateTime, date};

/// Every typed operation, each with all the arguments it can send.
///
/// If several operations send the same action, it's listed once for each of them.
pub(crate) fn operations() -> Vec<Operation> {
    [
        reading_datasets(),
        writing_datasets(),
        relationships(),
        resources(),
        resource_views(),
        people(),
        administration(),
        plugins(),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// What's known about a release's test site.
pub(crate) fn profile(release: &Release) -> SiteProfile {
    profile_with(release, None)
}

/// What's known about a site that runs a release and has one more plugin than the test site.
pub(crate) fn profile_with(release: &Release, plugin: Option<&str>) -> SiteProfile {
    SiteProfile::builder()
        .version(release.version.parse().unwrap())
        .plugins(release.plugins.iter().map(String::as_str).chain(plugin))
        .build()
}

/// An operation given twice: `plain` has only the arguments it can't do without, and `full` has all of them.
///
/// The arguments aren't written down here. They're read from the request `full` writes for the latest release: the
/// members of its body are its arguments, and so are its files.
pub(crate) fn typed<O: operation::Operation>(plain: &O, full: &O) -> Operation {
    let latest = supported().pop().expect("a release is supported");
    let endpoint = ApiEndpoint::builder()
        .base_url("https://data.example.org".parse().unwrap())
        // The plugin adds arguments to `api_token_create`. The test sites run without it, because every token would
        // have to say how long it works.
        .profile(profile_with(&latest, Some("expire_api_token")))
        .build()
        .unwrap();
    let (arguments, files) = form::sent(&endpoint.request(full).unwrap());
    let arguments = arguments.as_object().unwrap().keys().cloned();
    Operation {
        action: full.action().to_string(),
        arguments: arguments.chain(files.into_iter().map(|file| file.argument)).collect(),
        requirement: plain.requirement(),
        full_requirement: full.requirement(),
        since: None,
    }
}

/// An operation where every argument is required.
pub(crate) fn without_options<O: operation::Operation>(operation: &O) -> Operation {
    typed(operation, operation)
}

/// Some time.
fn noon() -> DateTime {
    date(2025, 1, 1).at(12, 0, 0, 0)
}

fn reading_datasets() -> Vec<Operation> {
    let search = PackageSearch::builder()
        .q(text("a"))
        .fq_list([text("b")])
        .sort([Order::ascending("name")])
        .rows(1)
        .start(1)
        .facet_field(["tags"])
        .facet_limit(1)
        .facet_mincount(1)
        .include_drafts()
        .include_deleted()
        .include_private()
        .use_default_schema()
        .extras(OtherFields::default().with("ext_bbox", "0,0,1,1"))
        .qf("title")
        .mm("1")
        .tie(0.5)
        .bf("a")
        .boost("b")
        .def_type("edismax");
    let show = PackageShow::builder("a").use_default_schema().include_plugin_data();
    let latest = CurrentPackageListWithResources::builder().limit(1).offset(1);
    vec![
        typed(&PackageSearch::builder().build(), &search.build()),
        typed(&PackageShow::builder("a").build(), &show.build()),
        typed(&PackageList::builder().build(), &PackageList::builder().limit(1).offset(1).build()),
        typed(&PackageAutocomplete::builder("a").build(), &PackageAutocomplete::builder("a").limit(1).build()),
        typed(&CurrentPackageListWithResources::builder().build(), &latest.build()),
    ]
}

/// A dataset draft and changes, with every field set.
fn whole_dataset() -> (DatasetDraft, DatasetChanges) {
    /// Sets every field of either one.
    macro_rules! whole {
        ($document:ident) => {
            $document::builder()
                .name("ab")
                .title("a")
                .notes("a")
                .url("a")
                .version("a")
                .author("a")
                .author_email("a@example.org")
                .maintainer("a")
                .maintainer_email("a@example.org")
                .license_id("cc-by")
                .visibility(Visibility::Private)
                .state(State::Active)
                .dataset_type("dataset")
                .owner_org("a")
                .plugin_data(OtherFields::default())
                .tags(["ab"])
                .groups(["a"])
                .extras([("a", "b")])
                .build()
                .unwrap()
        };
    }
    (whole!(DatasetDraft), whole!(DatasetChanges))
}

fn writing_datasets() -> Vec<Operation> {
    let (draft, changes) = whole_dataset();
    let none: [ResourceDraft; 0] = [];
    let create = PackageCreate::builder(&draft).id("a").resources(none.clone()).metadata_modified(noon());
    let update = || PackageUpdate::builder("a", &draft).resources(none.clone());
    let patch = PackagePatch::builder("a", &changes).resources(none.clone()).metadata_modified(noon());
    let revise = PackageRevise::builder("a").update("title", "b").remove("notes").include(["id"]);
    vec![
        typed(&PackageCreate::builder(&draft).build(), &create.build()),
        typed(&update().build(), &update().metadata_modified(noon()).build()),
        typed(&PackagePatch::builder("a", &changes).build(), &patch.build()),
        typed(&PackageRevise::builder("a").build(), &revise.build()),
        without_options(&PackageDelete::builder("a").build()),
        without_options(&DatasetPurge::builder("a").build()),
        without_options(&PackageResourceReorder::builder("a").order(["b"]).build()),
        without_options(&PackageOwnerOrgUpdate::builder("a", "b").build()),
        without_options(&BulkUpdatePrivate::builder("a").datasets(["b"]).build()),
        without_options(&BulkUpdatePublic::builder("a").datasets(["b"]).build()),
        without_options(&BulkUpdateDelete::builder("a").datasets(["b"]).build()),
    ]
}

fn relationships() -> Vec<Operation> {
    let list = PackageRelationshipsList::builder("a").id2("b").rel(RelationshipType::LinksTo);
    let create = || {
        PackageRelationshipCreate::builder()
            .subject("a")
            .relationship_type(RelationshipType::LinksTo)
            .object("b")
    };
    let update = || {
        PackageRelationshipUpdate::builder()
            .subject("a")
            .relationship_type(RelationshipType::LinksTo)
            .object("b")
    };
    let delete = PackageRelationshipDelete::builder()
        .subject("a")
        .relationship_type(RelationshipType::LinksTo)
        .object("b");
    vec![
        typed(&PackageRelationshipsList::builder("a").build(), &list.build()),
        typed(&create().build(), &create().comment("c").build()),
        typed(&update().build(), &update().comment("c").build()),
        without_options(&delete.build()),
    ]
}

fn resources() -> Vec<Operation> {
    /// Sets every field of a draft or of changes, except the id.
    macro_rules! whole {
        ($document:ident) => {
            $document::builder()
                .url("a")
                .name("a")
                .description("a")
                .format("a")
                .hash("a")
                .size(1)
                .mimetype("a")
                .mimetype_inner("a")
                .resource_type("a")
                .url_type("a")
                .cache_url("a")
                .cache_last_updated(noon())
                .created(noon())
                .last_modified(noon())
        };
    }
    let new = whole!(ResourceDraft).id("a").build();
    let (draft, changes) = (whole!(ResourceDraft).build(), whole!(ResourceChanges).build());
    let file = || Upload::new("a.csv", "b");
    let search = ResourceSearch::builder([("name", "a")]).order_by("name").limit(1).offset(1);
    let update = ResourceUpdate::builder("a", &draft).clear_upload().upload(file());
    let patch = ResourcePatch::builder("a", &changes).clear_upload().upload(file());
    vec![
        without_options(&ResourceShow::builder("a").build()),
        typed(&ResourceSearch::builder([("name", "a")]).build(), &search.build()),
        typed(
            &ResourceCreate::builder("a", &new).build(),
            &ResourceCreate::builder("a", &new).upload(file()).build(),
        ),
        typed(&ResourceUpdate::builder("a", &draft).build(), &update.build()),
        typed(&ResourcePatch::builder("a", &changes).build(), &patch.build()),
        without_options(&ResourceDelete::builder("a").build()),
        typed(&FormatAutocomplete::builder("a").build(), &FormatAutocomplete::builder("a").limit(1).build()),
    ]
}

fn resource_views() -> Vec<Operation> {
    let dataset = &recorded("2.12")["package_show"].response.body["result"];
    let dataset: Dataset = serde_json::from_value(dataset.clone()).unwrap();
    let filters = || OtherFields::default().with("filter_fields", "a").with("filter_values", "b");
    let create = || ResourceViewCreate::builder("a").title("b").view_type("c");
    let whole = create().description("d").id("e").config(filters());
    let update = ResourceViewUpdate::builder("a").title("b").description("c").config(filters());
    let of_resource = || ResourceCreateDefaultResourceViews::builder(&dataset.resources[0]);
    let of_dataset = || PackageCreateDefaultResourceViews::builder(&dataset);
    vec![
        without_options(&ResourceViewShow::builder("a").build()),
        without_options(&ResourceViewList::builder("a").build()),
        typed(&create().build(), &whole.build()),
        typed(&ResourceViewUpdate::builder("a").build(), &update.build()),
        without_options(&ResourceViewReorder::builder("a").order(["b"]).build()),
        without_options(&ResourceViewDelete::builder("a").build()),
        without_options(&ResourceViewClear::builder("a").build()),
        without_options(&ResourceViewClearAll::builder().build()),
        typed(&of_resource().build(), &of_resource().package(&dataset).create_datastore_views().build()),
        typed(&of_dataset().build(), &of_dataset().create_datastore_views().build()),
    ]
}
