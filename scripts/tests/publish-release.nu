use std/assert

const PUBLISH = path self ../publish-release.nu
const STUBS = path self bin

def main [] {
    let previous = [
        Device-Switcher-macos-arm64.zip
        Device-Switcher-macos-arm64.dmg
        obsolete.txt
    ]
    let assets = mktemp --suffix .json
    $env.PATH = [
        $STUBS
        ($nu.current-exe | path dirname)
    ]
    $env.TEST_ASSETS = $assets
    $previous | save --force $assets

    $env.FAIL_UPLOAD = 'yes'
    let failed = ^$nu.current-exe --no-config-file $PUBLISH nightly revision fixture/repo | complete
    assert ($failed.exit_code != 0)
    assert equal (open $assets) $previous

    $env.FAIL_UPLOAD = 'no'
    ^$nu.current-exe --no-config-file $PUBLISH nightly revision fixture/repo
    let published = open $assets | sort
    assert equal $published [Patchbay-macos-arm64.dmg Patchbay-macos-arm64.zip]

    $env.GITHUB_TOKEN = 'fixture'
    $env.TEST_COMMANDS = mktemp
    $env.FAIL_CHANGELOG = 'yes'
    let changelog = [
        nix
        run
        .#changelogithub
        --
        --to
        v1.2.3
    ]
    let failed = ^$nu.current-exe --no-config-file $PUBLISH stable v1.2.3 fixture/repo | complete
    assert ($failed.exit_code != 0)
    assert equal (commands) [$changelog]

    '' | save --force $env.TEST_COMMANDS
    $env.FAIL_CHANGELOG = 'no'
    ^$nu.current-exe --no-config-file $PUBLISH stable v1.2.3 fixture/repo
    assert equal (commands) [
        $changelog
        [
            gh
            release
            upload
            v1.2.3
            dist/Patchbay-macos-arm64.zip
            dist/Patchbay-macos-arm64.dmg
            --clobber
            --repo
            fixture/repo
        ]
    ]
    rm $assets $env.TEST_COMMANDS
}

def commands [] {
    open --raw $env.TEST_COMMANDS | lines | each { from json }
}
