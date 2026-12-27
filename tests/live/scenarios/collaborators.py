"""The collaborators of a dataset."""


def run(recorder):
    recorder.record("package_collaborator_list", {"id": "seeded-dataset"})
    recorder.record("package_collaborator_list", {"id": "seeded-dataset", "capacity": "member"}, case="capacity")
    recorder.record("package_collaborator_list_for_user", {"id": "collaborator", "capacity": "editor"})
    recorder.record("package_collaborator_create", {"id": "seeded-dataset", "user_id": "outsider", "capacity": "member"})
    recorder.record("package_collaborator_delete", {"id": "seeded-dataset", "user_id": "outsider"})
