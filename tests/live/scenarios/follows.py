"""Following datasets, groups and users, and listing who follows what."""


from sites import PASSWORD


def counts(recorder):
    """What a user follows, with a different number of each kind. CKAN counts them wrongly."""
    follower = recorder.name("follower")
    account = {"name": follower, "email": f"{follower}@example.org", "password": PASSWORD}
    identifier = recorder.must("user_create", account)["id"]
    recorder.tokens[follower] = recorder.must("api_token_create", {"user": follower, "name": "recorded"})["token"]
    followed = {
        "dataset": ["seeded-dataset", "seeded-related-dataset"],
        "group": ["seeded-group", "seeded-organization", "seeded-parent-organization"],
        "user": ["org-admin", "org-editor", "org-member"],
    }
    for kind, names in followed.items():
        for name in names:
            recorder.must(f"follow_{kind}", {"id": name}, follower)
    for kind in ("dataset_", "group_", "organization_", "user_", ""):
        recorder.record(f"{kind}followee_count", {"id": follower}, case="several")
    recorder.record("followee_count", {"id": identifier}, case="several-by-id")
    recorder.record("followee_list", {"id": follower}, case="several")
    recorder.must("user_delete", {"id": follower})


def run(recorder):
    follower = "outsider"
    subjects = {"dataset": "seeded-related-dataset", "group": "seeded-parent-group", "user": "org-admin"}
    for kind, name in subjects.items():
        recorder.record(f"am_following_{kind}", {"id": name}, user=follower)
        recorder.record(f"follow_{kind}", {"id": name}, user=follower)
        recorder.record(f"am_following_{kind}", {"id": name}, case="yes", user=follower)
        recorder.record(f"follow_{kind}", {"id": name}, case="again", user=follower, error={"2.10": "Validation Error"})
        recorder.record(f"unfollow_{kind}", {"id": name}, user=follower)
        recorder.record(f"unfollow_{kind}", {"id": name}, case="not-followed", user=follower, error={"2.10": "Not Found Error"})
    followed = {"dataset": "seeded-dataset", "group": "seeded-group", "organization": "seeded-organization", "user": "org-editor"}
    for kind, name in followed.items():
        recorder.record(f"{kind}_follower_count", {"id": name})
        recorder.record(f"{kind}_follower_list", {"id": name})
        recorder.record(f"{kind}_followee_count", {"id": follower}, user=follower)
        recorder.record(f"{kind}_followee_list", {"id": follower}, user=follower)
    counts(recorder)
    recorder.record("followee_count", {"id": follower}, user=follower)
    recorder.record("followee_list", {"id": follower}, user=follower)
    recorder.record("followee_list", {"id": follower, "q": "seeded"}, case="filtered", user=follower)
