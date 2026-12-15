vm:
    tart run --no-graphics \
        --dir=lab:{{invocation_directory()}} \
        debian

ssh:
    ssh admin@$(tart ip debian)
