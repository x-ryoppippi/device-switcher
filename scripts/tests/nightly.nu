use std/assert

const NIGHTLY = path self ../nightly.nu
const STUBS = path self bin

def main [] {
    $env.PATH = [
        $STUBS
        ($nu.current-exe | path dirname)
    ]
    $env.GITHUB_OUTPUT = mktemp
    $env.TEST_NIGHTLY_SHA = 'previous'
    for case in [
        {
            runs: []
            build: false
        }
        {
            runs: [
                {status: queued, conclusion: null}
            ]
            build: false
        }
        {
            runs: [
                {status: in_progress, conclusion: null}
            ]
            build: false
        }
        {
            runs: [
                {status: completed, conclusion: failure}
            ]
            build: false
        }
        {
            runs: [
                {status: completed, conclusion: cancelled}
            ]
            build: false
        }
        {
            runs: [
                {status: completed, conclusion: success}
            ]
            build: true
        }
    ] {
        $env.TEST_CI_RESPONSE = {workflow_runs: $case.runs} | to json --raw
        check $case.build
        check $case.build --force
    }

    $env.TEST_NIGHTLY_SHA = 'candidate'
    check false
    check true --force
    $env.TEST_CI_RESPONSE = 'api-error'
    '' | save --force $env.GITHUB_OUTPUT
    let failed = ^$nu.current-exe --no-config-file $NIGHTLY fixture/repo candidate --force | complete
    assert ($failed.exit_code != 0)
    assert equal (open --raw $env.GITHUB_OUTPUT) ''
    rm $env.GITHUB_OUTPUT
}

def check [build: bool, --force] {
    '' | save --force $env.GITHUB_OUTPUT
    let flags = if $force { [--force] } else { [] }
    let notice = ^$nu.current-exe --no-config-file $NIGHTLY fixture/repo candidate ...$flags
    assert ($notice | str starts-with '::notice title=Nightly::')
    assert equal (open --raw $env.GITHUB_OUTPUT | lines) [sha=candidate $'build=($build)']
}
