//! The operations on groups, organizations and users, to compare with the action lists.

use crate::{
    coverage::Operation,
    operations::{typed, without_options},
};
use ckan::{
    http::{
        Upload,
        operation::{
            AmFollowingDataset,
            AmFollowingGroup,
            AmFollowingUser,
            ApiTokenCreate,
            ApiTokenList,
            ApiTokenRevoke,
            DatasetFolloweeCount,
            DatasetFolloweeList,
            DatasetFollowerCount,
            DatasetFollowerList,
            FollowDataset,
            FollowGroup,
            FollowUser,
            FolloweeCount,
            FolloweeList,
            GroupAutocomplete,
            GroupCreate,
            GroupDelete,
            GroupFolloweeCount,
            GroupFolloweeList,
            GroupFollowerCount,
            GroupFollowerList,
            GroupList,
            GroupListAllFields,
            GroupListAuthz,
            GroupMemberCreate,
            GroupMemberDelete,
            GroupPackageShow,
            GroupPatch,
            GroupPurge,
            GroupShow,
            GroupUpdate,
            MemberCreate,
            MemberDelete,
            MemberList,
            MemberRolesList,
            OrganizationAutocomplete,
            OrganizationCreate,
            OrganizationDelete,
            OrganizationFolloweeCount,
            OrganizationFolloweeList,
            OrganizationFollowerCount,
            OrganizationFollowerList,
            OrganizationList,
            OrganizationListAllFields,
            OrganizationListForUser,
            OrganizationMemberCreate,
            OrganizationMemberDelete,
            OrganizationPatch,
            OrganizationPurge,
            OrganizationShow,
            OrganizationUpdate,
            PackageCollaboratorCreate,
            PackageCollaboratorDelete,
            PackageCollaboratorList,
            PackageCollaboratorListForUser,
            UnfollowDataset,
            UnfollowGroup,
            UnfollowUser,
            UserAutocomplete,
            UserCreate,
            UserDelete,
            UserFolloweeCount,
            UserFolloweeList,
            UserFollowerCount,
            UserFollowerList,
            UserInvite,
            UserList,
            UserListNames,
            UserPatch,
            UserShow,
            UserShowSelf,
            UserUpdate,
        },
    },
    model::{
        ActivityEmails,
        Capacity,
        GroupChanges,
        GroupDraft,
        GroupField,
        GroupOrder,
        MemberDraft,
        MemberType,
        OrganizationChanges,
        OrganizationDraft,
        OtherFields,
        PasswordHash,
        Permission,
        RecordId,
        SecretToken,
        State,
        SysadminRights,
        UserChanges,
        UserDraft,
        UserOrder,
    },
};
use std::time::Duration;

/// Every typed operation on groups, organizations, their members, users, collaborators, tokens and followers, each with
/// all the arguments it can send.
pub(crate) fn people() -> Vec<Operation> {
    [groups(), organizations(), members(), users(), collaborators(), api_tokens(), follows()]
        .into_iter()
        .flatten()
        .collect()
}

/// An image.
fn image() -> Upload {
    Upload::new("a.png", "b")
}

/// A group's only user.
fn member() -> [MemberDraft; 1] {
    [("a", Capacity::Member).into()]
}

/// Sets every field of a group or organization draft, or of changes to one.
macro_rules! whole_group {
    ($document:ident) => {
        $document::builder()
            .name("ab")
            .title("a")
            .description("a")
            .image_url("a")
            .approval_status("approved")
            .state(State::Active)
            .groups(["a"])
            .extras([("a", "b")])
            .build()
            .unwrap()
    };
}

/// A group draft and changes, with every field set.
fn whole_group() -> (GroupDraft, GroupChanges) {
    (whole_group!(GroupDraft), whole_group!(GroupChanges))
}

/// An organization draft and changes, with every field set.
fn whole_organization() -> (OrganizationDraft, OrganizationChanges) {
    (whole_group!(OrganizationDraft), whole_group!(OrganizationChanges))
}

fn groups() -> Vec<Operation> {
    let (draft, changes) = whole_group();
    let sort = GroupOrder::ascending(GroupField::Name);
    let names = GroupList::builder().q("a").sort(sort).limit(1).offset(1).groups(["ab"]).group_type("a");
    let full = GroupListAllFields::builder()
        .q("a")
        .sort(sort)
        .limit(1)
        .offset(1)
        .groups(["ab"])
        .group_type("a")
        .include_dataset_count()
        .include_extras()
        .include_groups()
        .include_users();
    let show = GroupShow::builder("a")
        .include_datasets()
        .without_dataset_count()
        .without_extras()
        .without_users()
        .without_groups()
        .without_followers()
        .include_member_count();
    let create = GroupCreate::builder(&draft)
        .id("a")
        .group_type("b")
        .users(member())
        .packages(["a"])
        .image_upload(image());
    let update = GroupUpdate::builder("a", &draft).users(member()).packages(["a"]).image_upload(image());
    let patch = GroupPatch::builder("a", &changes).users(member()).packages(["a"]).image_upload(image());
    let authz = GroupListAuthz::builder().am_member().include_dataset_count().include_member_count();
    vec![
        typed(&GroupList::builder().build(), &names.build()),
        typed(&GroupListAllFields::builder().build(), &full.build()),
        typed(&GroupShow::builder("a").build(), &show.build()),
        typed(&GroupAutocomplete::builder("a").build(), &GroupAutocomplete::builder("a").limit(1).build()),
        typed(&GroupCreate::builder(&draft).build(), &create.build()),
        typed(&GroupUpdate::builder("a", &draft).users(member()).build(), &update.build()),
        typed(&GroupPatch::builder("a", &changes).build(), &patch.build()),
        without_options(&GroupDelete::builder("a").build()),
        without_options(&GroupPurge::builder("a").build()),
        without_options(&GroupMemberCreate::builder("a", "b").role(Capacity::Admin).build()),
        without_options(&GroupMemberDelete::builder("a", "b").build()),
        typed(&GroupListAuthz::builder().build(), &authz.build()),
        typed(&GroupPackageShow::builder("a").build(), &GroupPackageShow::builder("a").limit(1).build()),
    ]
}

fn organizations() -> Vec<Operation> {
    let (draft, changes) = whole_organization();
    let sort = GroupOrder::ascending(GroupField::Name);
    let names = OrganizationList::builder()
        .q("a")
        .sort(sort)
        .limit(1)
        .offset(1)
        .organizations(["ab"])
        .organization_type("a");
    let full = OrganizationListAllFields::builder()
        .q("a")
        .sort(sort)
        .limit(1)
        .offset(1)
        .organizations(["ab"])
        .organization_type("a")
        .include_dataset_count()
        .include_extras()
        .include_groups()
        .include_users();
    let show = OrganizationShow::builder("a")
        .include_datasets()
        .without_dataset_count()
        .without_extras()
        .without_users()
        .without_groups()
        .without_followers()
        .include_member_count();
    let create = OrganizationCreate::builder(&draft)
        .id("a")
        .organization_type("b")
        .users(member())
        .image_upload(image());
    let update = OrganizationUpdate::builder("a", &draft).users(member()).image_upload(image());
    let patch = OrganizationPatch::builder("a", &changes).users(member()).image_upload(image());
    let for_user = OrganizationListForUser::builder()
        .id("a")
        .permission(Permission::Read)
        .include_dataset_count()
        .include_member_count();
    vec![
        typed(&OrganizationList::builder().build(), &names.build()),
        typed(&OrganizationListAllFields::builder().build(), &full.build()),
        typed(&OrganizationShow::builder("a").build(), &show.build()),
        typed(
            &OrganizationAutocomplete::builder("a").build(),
            &OrganizationAutocomplete::builder("a").limit(1).build(),
        ),
        typed(&OrganizationCreate::builder(&draft).build(), &create.build()),
        typed(&OrganizationUpdate::builder("a", &draft).users(member()).build(), &update.build()),
        typed(&OrganizationPatch::builder("a", &changes).build(), &patch.build()),
        without_options(&OrganizationDelete::builder("a").build()),
        without_options(&OrganizationPurge::builder("a").build()),
        without_options(&OrganizationMemberCreate::builder("a", "b").role(Capacity::Admin).build()),
        without_options(&OrganizationMemberDelete::builder("a", "b").build()),
        typed(&OrganizationListForUser::builder().build(), &for_user.build()),
    ]
}

fn members() -> Vec<Operation> {
    let list = MemberList::builder("a").object_type(MemberType::User).capacity(Capacity::Member);
    let create = MemberCreate::builder("a", "b").object_type(MemberType::Package).capacity(Capacity::Public);
    vec![
        typed(&MemberList::builder("a").build(), &list.build()),
        typed(&MemberRolesList::builder().build(), &MemberRolesList::builder().group_type("group").build()),
        without_options(&create.build()),
        without_options(&MemberDelete::builder("a", "b").object_type(MemberType::Package).build()),
    ]
}

fn users() -> Vec<Operation> {
    /// Sets every field of a draft or of changes.
    macro_rules! whole {
        ($document:ident) => {
            $document::builder()
                .name("ab")
                .email("a@example.org")
                .fullname("a")
                .about("a")
                .image_url("a")
                .activity_streams_email_notifications(ActivityEmails::On)
                .state(State::Active)
                .sysadmin(SysadminRights::Revoked)
                .plugin_extras(OtherFields::default())
                .build()
                .unwrap()
        };
    }
    /// Sets every argument of either list.
    macro_rules! list {
        ($operation:ident) => {
            $operation::builder()
                .q("a")
                .email("a@example.org")
                .order_by(UserOrder::Name)
                .include_site_user()
                .build()
        };
    }
    /// Sets every flag of a call that shows a user.
    macro_rules! show {
        ($builder:expr) => {
            $builder
                .include_datasets()
                .include_num_followers()
                .include_password_hash()
                .include_plugin_extras()
                .build()
        };
    }
    let (draft, changes) = (whole!(UserDraft), whole!(UserChanges));
    let nothing = UserChanges::builder().build().unwrap();
    let hash = || PasswordHash::from("a");
    let create = || UserCreate::builder(&draft, "a").id("a").with_apitoken().image_upload(image()).build();
    vec![
        typed(&UserList::builder().build(), &list!(UserList)),
        typed(&UserListNames::builder().build(), &list!(UserListNames)),
        typed(&UserShow::builder("a").build(), &show!(UserShow::builder("a"))),
        typed(&UserShowSelf::builder().build(), &show!(UserShowSelf::builder())),
        typed(
            &UserAutocomplete::builder("a").build(),
            &UserAutocomplete::builder("a").limit(1).ignore_self().build(),
        ),
        typed(&UserCreate::builder(&draft, "a").build(), &create()),
        without_options(&UserCreate::builder(&draft, hash()).build()),
        typed(
            &UserUpdate::builder("a", &draft).build(),
            &UserUpdate::builder("a", &draft).password("a").image_upload(image()).build(),
        ),
        without_options(&UserUpdate::builder("a", &draft).password(hash()).build()),
        typed(
            &UserPatch::builder("a", &nothing).build(),
            &UserPatch::builder("a", &changes).password("a").image_upload(image()).build(),
        ),
        without_options(&UserPatch::builder("a", &nothing).password(hash()).build()),
        without_options(&UserInvite::builder("a@example.org", "a").role(Capacity::Member).build()),
        without_options(&UserDelete::builder("a").build()),
    ]
}

fn collaborators() -> Vec<Operation> {
    let list = PackageCollaboratorList::builder("a").capacity(Capacity::Editor);
    let for_user = PackageCollaboratorListForUser::builder("a").capacity(Capacity::Editor);
    vec![
        typed(&PackageCollaboratorList::builder("a").build(), &list.build()),
        typed(&PackageCollaboratorListForUser::builder("a").build(), &for_user.build()),
        without_options(&PackageCollaboratorCreate::builder("a", "b").capacity(Capacity::Editor).build()),
        without_options(&PackageCollaboratorDelete::builder("a", "b").build()),
    ]
}

fn api_tokens() -> Vec<Operation> {
    let token: SecretToken = "a".parse().unwrap();
    let expiring = ApiTokenCreate::builder("a", "b").expires_in(Duration::from_secs(1));
    vec![
        without_options(&ApiTokenList::builder("a").build()),
        typed(&ApiTokenCreate::builder("a", "b").build(), &expiring.build()),
        without_options(&ApiTokenRevoke::builder(RecordId::from("a")).build()),
        without_options(&ApiTokenRevoke::builder(token).build()),
    ]
}

fn follows() -> Vec<Operation> {
    /// Builds calls that take one record and nothing else.
    macro_rules! of_one_record {
        ($($operation:ident)*) => { [$( without_options(&$operation::builder("a").build()) ),*] };
    }
    let of_one_record = of_one_record! {
        FollowDataset
        UnfollowDataset
        AmFollowingDataset
        FollowGroup
        UnfollowGroup
        AmFollowingGroup
        FollowUser
        UnfollowUser
        AmFollowingUser
        DatasetFollowerCount
        DatasetFollowerList
        DatasetFolloweeCount
        DatasetFolloweeList
        GroupFollowerCount
        GroupFollowerList
        GroupFolloweeCount
        GroupFolloweeList
        OrganizationFollowerCount
        OrganizationFollowerList
        OrganizationFolloweeCount
        OrganizationFolloweeList
        UserFollowerCount
        UserFollowerList
        UserFolloweeCount
        UserFolloweeList
        FolloweeCount
    };
    let list = typed(&FolloweeList::builder("a").build(), &FolloweeList::builder("a").q("b").build());
    of_one_record.into_iter().chain([list]).collect()
}
