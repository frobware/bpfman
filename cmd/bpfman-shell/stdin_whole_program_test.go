package main

import (
	"bytes"
	"context"
	"errors"
	"fmt"
	"os"
	"path/filepath"
	"strings"
	"testing"
	"time"

	"github.com/stretchr/testify/assert"
	"github.com/stretchr/testify/require"

	"github.com/bpfman/bpfman/cmd/bpfman-shell/driver"
	"github.com/bpfman/bpfman/cmd/bpfman-shell/shell/ir"
	"github.com/bpfman/bpfman/cmd/bpfman-shell/shell/runtime"
	"github.com/bpfman/bpfman/cmd/internal/cli"
)

func runWholeProgramStdin(t *testing.T, script string) (string, string, error) {
	t.Helper()

	return runWholeProgramStdinContext(t, t.Context(), script)
}

func runWholeProgramStdinContext(t *testing.T, ctx context.Context, script string) (string, string, error) {
	t.Helper()

	var outBuf, errBuf bytes.Buffer
	cli := &cli.CLI{Out: &outBuf, Err: &errBuf}
	lr := driver.NewScannerReader(strings.NewReader(script), nil)

	err := driver.Run(ctx, driver.Config{
		CLI:          cli,
		LineReader:   lr,
		Session:      runtime.NewSession(),
		File:         "<stdin>",
		NoCheck:      false,
		Fallback:     commandFallback,
		BindFallback: bindCommandFallback,
		MakeAssert:   makeExecAssert,
	})
	return outBuf.String(), errBuf.String(), err
}

func TestScriptRun_StdinWholeProgram_HonoursContextDeadline(t *testing.T) {
	t.Parallel()

	ctx, cancel := context.WithTimeout(t.Context(), 50*time.Millisecond)
	defer cancel()

	stdout, stderr, err := runWholeProgramStdinContext(t, ctx, "exec sleep 5\nprint after\n")
	require.ErrorIs(t, err, context.DeadlineExceeded)
	assert.Empty(t, stdout)
	assert.Empty(t, stderr)
}

func TestScriptRun_StdinWholeProgram_PropagatesPlainCancellationCause(t *testing.T) {
	t.Parallel()

	ctx, cancel := context.WithCancelCause(t.Context())
	cause := errors.New("interrupted by signal")
	time.AfterFunc(50*time.Millisecond, func() {
		cancel(cause)
	})

	stdout, stderr, err := runWholeProgramStdinContext(t, ctx, "exec sleep 5\nprint after\n")
	require.ErrorIs(t, err, cause)
	assert.Empty(t, stdout)
	assert.Empty(t, stderr)
}

func TestScriptRun_StdinWholeProgram_ForwardDefVisible(t *testing.T) {
	t.Parallel()

	script := "hello\ndef hello() { print from-stdin }\n"
	stdout, stderr, err := runWholeProgramStdin(t, script)
	require.NoError(t, err)
	assert.Equal(t, []string{"from-stdin"}, exactOutputLines(stdout))
	assert.Empty(t, stderr)
}

//nolint:paralleltest // This test changes process cwd via t.Chdir to verify stdin import resolution semantics.
func TestScriptRun_StdinWholeProgram_ImportResolvesFromCwd(t *testing.T) {
	dir := t.TempDir()
	require.NoError(t, os.WriteFile(filepath.Join(dir, "lib.bpfman"), []byte("def hi() { print cwd-lib }\n"), 0o644))

	t.Chdir(dir)

	script := "import ./lib.bpfman\nhi\n"
	stdout, stderr, err := runWholeProgramStdin(t, script)
	require.NoError(t, err)
	assert.Equal(t, []string{"cwd-lib"}, exactOutputLines(stdout))
	assert.Empty(t, stderr)
}

func TestScriptRun_NegatedPathExistsRejectsSymlinkLoop(t *testing.T) {
	t.Parallel()

	root := t.TempDir()
	missing := filepath.Join(root, "missing")
	stdout, stderr, err := runWholeProgramStdin(t, fmt.Sprintf("require not path-exists %q\nprint absent\n", missing))
	require.NoError(t, err, stderr)
	assert.Equal(t, "absent\n", stdout)

	cycle := filepath.Join(root, "cycle")
	require.NoError(t, os.Symlink("cycle", cycle))
	stdout, stderr, err = runWholeProgramStdin(t, fmt.Sprintf("require not path-exists %q\nprint absent\n", cycle))
	require.Error(t, err)
	assert.Empty(t, stdout)
	assert.Contains(t, stderr, "too many levels of symbolic links")
	assert.Contains(t, stderr, cycle)
}

func TestScriptRun_NegativeCommandStatusRequiresAnOutcome(t *testing.T) {
	t.Parallel()
	checkCommandOutcomeContract(t, runWholeProgramStdin)
}

func TestScriptRun_DynamicListIndex(t *testing.T) {
	t.Parallel()
	checkDynamicListIndexContract(t, runWholeProgramStdin)
}

func checkDynamicListIndexContract(t *testing.T, run func(*testing.T, string) (string, string, error)) {
	t.Helper()
	for _, tc := range []struct{ index, want string }{
		{"'-0'", "42"}, {"'-00'", "42"}, {"'+0'", "42"}, {"'00'", "42"}, {"'01'", "43"},
		{"'-1'", ""}, {"'1.0'", ""}, {"' 0'", ""}, {"'2'", ""}, {"'18446744073709551616'", ""},
		{"(jq '1.0' null)", "43"}, {"(jq '-0.0' null)", "42"},
		{"(jq '0.1' null)", ""}, {"(jq '1e100' null)", ""}, {"(jq '-1.0' null)", ""},
		{"100e-2", "43"}, {"0.0001e4", "43"}, {"-0.00e99", "42"},
		{"1.00000000000000000001", ""}, {"1e-4096", ""},
		{"9223372036854775808.0", ""}, {"18446744073709551616", ""},
	} {
		t.Run(fmt.Sprintf("%q", tc.index), func(t *testing.T) {
			script := "defer print cleaned\nlet xs = (jq . '[42,43]')\nlet i = " + tc.index + "\nprint $xs[$i]\n"
			stdout, stderr, err := run(t, script)
			if tc.want == "" {
				require.Error(t, err)
				assert.Contains(t, stderr, "index")
				assert.Equal(t, "cleaned\n", stdout)
				return
			}
			require.NoError(t, err, stderr)
			assert.Equal(t, tc.want+"\ncleaned\n", stdout)
		})
	}
	t.Run("exact jq literal", func(t *testing.T) {
		for _, filter := range []string{"1.00000000000000000001", "(-1e-400)"} {
			script := "defer print cleaned\nlet xs = (jq . '[42,43]')\nlet i = (jq '" + filter + "' null)\nprint $xs[$i]\n"
			stdout, stderr, err := run(t, script)
			require.Error(t, err, filter)
			assert.Contains(t, stderr, "list index must be a whole number")
			assert.Equal(t, "cleaned\n", stdout)
		}
	})
	t.Run("explicit rounding", func(t *testing.T) {
		stdout, stderr, err := run(t, "let xs = (jq . '[42,43]')\nlet i = (jq '1.00000000000000000001 | floor' null)\nprint $xs[$i]\n")
		require.NoError(t, err, stderr)
		assert.Equal(t, "43\n", stdout)
	})
}

func TestScriptRun_NumericComparison(t *testing.T) {
	t.Parallel()
	checkNumericComparisonContract(t, runWholeProgramStdin)
}

func checkNumericComparisonContract(t *testing.T, run func(*testing.T, string) (string, string, error)) {
	t.Helper()
	for _, assertion := range []string{
		"$precise > 1",
		"$precise != 1",
		"1.0 == 1",
		"0.00120 == 12E-4",
		"12e+1 == 120.0",
		"-1.2E+2 == -120",
		"1e+2+3 == 103",
		"1+2 == 3",
		"(jq '12e+1' null) == 120.0",
		"-1.01 < -1",
		"1.01 > 1",
		"-0e4096 == 0",
		"1e-4096 > 0",
		"-1e-4096 < 0",
		"1e308 > 9e307",
		"9007199254740993 > 9007199254740992.0",
		"'1.0' != '1'",
		"'10' < '2'",
	} {
		t.Run(assertion, func(t *testing.T) {
			_, stderr, err := run(t, "let precise = (jq '1.00000000000000000001' null)\nassert "+assertion+"\n")
			require.NoError(t, err, stderr)
		})
	}
	t.Run("argv spelling", func(t *testing.T) {
		stdout, stderr, err := run(t, "print release+1 -1.2E+2 1e+2/file\n")
		require.NoError(t, err, stderr)
		assert.Equal(t, "release + 1 -1.2E+2 1e + 2/file\n", stdout)
	})
}

func TestScriptRun_QueryOutcomes(t *testing.T) {
	t.Parallel()
	checkQueryOutcomeContract(t, runWholeProgramStdin)
}

func checkQueryOutcomeContract(t *testing.T, run func(*testing.T, string) (string, string, error)) {
	t.Helper()
	for _, tc := range []struct{ filter, input, diagnostic string }{
		{"empty", "null", ""},
		{".", "{", "input is not valid JSON"},
		{".", "1e400", "jq: input"},
		{"type", `{"nested":[-1e400]}`, "jq: input"},
		{".n", `{"n":1e400,"n":0}`, "jq: input contains a number out of range"},
		{".nested", `{"nested":[{"n":-1e400,"n":0}]}`, "jq: input contains a number out of range"},
		{"1e400", "null", "jq: JSON output"},
		{"1, {nested: [-1e400]}", "null", "jq: JSON output"},
		{"nan", "null", "jq: JSON output"},
		{`1, error("query failed")`, "null", "query failed"},
		{"halt", "null", "halt error (status 0)"},
		{"1, halt", "null", "halt error"},
		{`try halt catch "caught"`, "null", "halt error"},
		{"halt(17)", "null", "halt error (status 17)"},
		{"halt(17.0)", "null", "halt error (status 17)"},
		{"halt(1.5)", "null", "halt status must be a signed 32-bit integer"},
		{"halt_error(2147483648)", "null", "halt status must be a signed 32-bit integer"},
		{`halt_error("17")`, "null", "halt status must be a signed 32-bit integer"},
		{`1, (try halt(17) catch "caught")`, "null", "halt error (status 17)"},
		{`("private " + "payload") | halt_error`, "null", "halt error (status 5)"},
		{`1, (try (("private " + "payload") | halt_error(23)) catch "caught")`, "null", "halt error (status 23)"},
	} {
		t.Run(tc.filter, func(t *testing.T) {
			script := "defer print cleaned\nlet result = (jq '" + tc.filter + "' '" + tc.input + "')\n"
			if tc.diagnostic == "" {
				script += "assert missing $result\nassert null (jq . null)\nlet threaded = 'null' |> jq empty\nassert $threaded.ok\n"
				script += "let converted = $result |> jq type\nassert $converted == 'null'\n"
				script += "let nested = (jq type (jq empty null))\nassert $nested == 'null'\n"
			}
			stdout, stderr, err := run(t, script+"print continued\n")
			if tc.diagnostic == "" {
				require.NoError(t, err, stderr)
				assert.Equal(t, "continued\ncleaned\n", stdout)
				return
			}
			require.Error(t, err)
			assert.Contains(t, stderr, tc.diagnostic)
			assert.NotContains(t, stderr, "private payload")
			assert.Equal(t, "cleaned\n", stdout)
		})
	}

	t.Run("JSON object ordering", func(t *testing.T) {
		stdout, stderr, err := run(t, `print (jq tostring '{"b":1,"a":{"d":4,"c":3}}')
`)
		require.NoError(t, err, stderr)
		assert.Equal(t, "{\"a\":{\"c\":3,\"d\":4},\"b\":1}\n", stdout)
	})

	t.Run("number token limit", func(t *testing.T) {
		atLimit := "1e" + strings.Repeat("0", 16382)
		for _, tc := range []struct{ name, expression string }{
			{"input", "jq . '" + atLimit + "'"},
			{"result", "jq '" + atLimit + "' null"},
			{"fromjson result", "jq 'fromjson' ('" + atLimit + "')"},
		} {
			t.Run(tc.name, func(t *testing.T) {
				stdout, stderr, err := run(t, "print ("+tc.expression+")\n")
				require.NoError(t, err, stderr)
				assert.Equal(t, "1\n", stdout)
			})
		}

		_, stderr, err := run(t, "print (jq . '"+atLimit+"0')\n")
		require.Error(t, err)
		assert.Contains(t, stderr, "jq: input contains a number out of range")
	})

	largeInteger := "1" + strings.Repeat("0", 400) + "1"
	stdout, stderr, err := run(t, `let result = (jq '. == 1e308' '1e308')
assert $result
let duplicate = (jq '.n' '{"n":1,"n":2}')
assert $duplicate == 2
let text = (jq '.n' '{"n":"escaped \" quote and 1e400"}')
assert $text == 'escaped " quote and 1e400'
let integer = (jq '.' '`+largeInteger+`')
print $integer
`)
	require.NoError(t, err, stderr)
	assert.Equal(t, largeInteger+"\n", stdout)
}

func checkCommandOutcomeContract(t *testing.T, run func(*testing.T, string) (string, string, error)) {
	t.Helper()

	missing := filepath.Join(t.TempDir(), "missing-command")
	for _, prefix := range []string{"assert fail", "assert not ok", "require fail", "require not ok"} {
		stdout, stderr, err := run(t, prefix+" exec false\nprint continued\n")
		require.NoError(t, err, "%s: %s", prefix, stderr)
		assert.Equal(t, "continued\n", stdout, prefix)
	}
	stdout, stderr, err := run(t, "let result <- exec sh -c 'exit 7'\nprint $result.exit_code\n")
	require.NoError(t, err, stderr)
	assert.Equal(t, "7\n", stdout)

	for _, prefix := range []string{"assert fail", "assert not ok", "require fail", "require not ok", "let result <-"} {
		for _, tc := range []struct{ call, diagnostic string }{
			{fmt.Sprintf("exec %q", missing), "command not found"},
			{"process children invalid", "process children:"},
			{"registry bogus", "unknown subcommand"},
		} {
			script := prefix + " " + tc.call + "\nprint continued\n"
			stdout, stderr, err := run(t, script)
			require.Error(t, err, "%q", script)
			assert.Empty(t, stdout, "%q", script)
			assert.Contains(t, stderr, tc.diagnostic, "%q", script)
			if tc.diagnostic == "command not found" {
				assert.Contains(t, stderr, missing, "%q", script)
			}
		}
	}
}

func TestScriptRun_InterruptedWaitCannotSatisfyFailureAssertion(t *testing.T) {
	t.Parallel()

	ctx, cancel := context.WithCancelCause(t.Context())
	defer cancel(nil)
	var stdout, stderr bytes.Buffer
	script := "guard worker <- start sleep 30\ndefer kill $worker\ndefer print cleaned\nassert fail wait $worker\nprint after\n"
	err := driver.Run(ctx, driver.Config{
		CLI:          &cli.CLI{Out: &stdout, Err: &stderr},
		LineReader:   driver.NewScannerReader(strings.NewReader(script), nil),
		Session:      runtime.NewSession(),
		File:         "<stdin>",
		Fallback:     commandFallback,
		BindFallback: bindCommandFallback,
		MakeAssert: func(cli *cli.CLI, session *runtime.Session) func(*ir.Assert, *runtime.Env) error {
			runAssert := makeExecAssert(cli, session)
			return func(a *ir.Assert, env *runtime.Env) error {
				cancel(errInterrupted)
				return runAssert(a, env)
			}
		},
	})
	require.ErrorIs(t, err, errInterrupted, stderr.String())
	assert.Equal(t, "cleaned\n", stdout.String())
}

func TestScriptRun_KillErrorsPropagateThroughBind(t *testing.T) {
	t.Parallel()

	for _, head := range []string{"guard result <-", "assert fail"} {
		t.Run(head, func(t *testing.T) {
			t.Parallel()

			script := "guard p <- start sleep 30\ndefer kill $p\ndefer print cleaned\n" +
				head + " kill --grace=-1s $p\nprint after\n"
			stdout, stderr, err := runWholeProgramStdin(t, script)
			require.Error(t, err)
			assert.Equal(t, "cleaned\n", stdout)
			assert.Contains(t, stderr, "--grace must not be negative")
		})
	}
}

func TestScriptRun_DeferredKillErrorReportsFailureAndContinuesCleanup(t *testing.T) {
	t.Parallel()

	script := "guard p <- start sleep 30\ndefer kill $p\ndefer print cleaned\n" +
		"defer kill --grace=-1s $p\nprint body\n"
	stdout, stderr, err := runWholeProgramStdin(t, script)
	require.EqualError(t, err, "1 defer(s) failed")
	assert.Equal(t, "body\ncleaned\n", stdout)
	assert.Contains(t, stderr, "[defer] FAIL")
	assert.Contains(t, stderr, "--grace must not be negative")
}

func TestScriptRun_CommandLookupPreservesPermissionFailure(t *testing.T) {
	t.Parallel()

	dir := t.TempDir()
	blocked := filepath.Join(dir, "not-executable")
	require.NoError(t, os.WriteFile(blocked, []byte("#!/bin/sh\n"), 0o600))
	for _, tc := range []struct {
		path string
		want string
	}{
		{blocked, "permission denied"},
		{filepath.Join(dir, "missing"), "command not found"},
	} {
		stdout, stderr, err := runWholeProgramStdin(t, fmt.Sprintf("guard _ <- exec %q\n", tc.path))
		require.Error(t, err)
		assert.Empty(t, stdout)
		assert.Contains(t, stderr, tc.path)
		assert.Contains(t, stderr, tc.want)
	}
}

func TestScriptRun_CommandAssertionsPropagateInvocationErrors(t *testing.T) {
	t.Parallel()

	for _, tc := range []struct {
		command string
		message string
	}{
		{"program list", "domain commands require"},
		{"jq \"broken[\" \"not-json\"", "parse"},
		{"start " + filepath.Join(t.TempDir(), "missing"), "no such file or directory"},
		{"net release \"wrong\"", "expected a $pair argument"},
	} {
		t.Run(tc.command, func(t *testing.T) {
			t.Parallel()

			stdout, stderr, err := runWholeProgramStdin(t, "assert fail "+tc.command+"\nprint after\n")
			require.Error(t, err)
			assert.Contains(t, stderr, tc.message)
			assert.Empty(t, stdout)
		})
	}
}

func TestScriptRun_BpfmanBindSeparatesExitFromLaunchError(t *testing.T) {
	bin := filepath.Join(t.TempDir(), "bpfman")
	t.Setenv("BPFMAN_BIN", bin)
	script := "assert fail bpfman program list\nprint after\n"
	for _, statement := range []string{
		"assert fail bpfman program list",
		"let _ <- bpfman program list",
		"guard _ <- bpfman program list",
	} {
		stdout, stderr, err := runWholeProgramStdin(t, statement+"\nprint after\n")
		require.Error(t, err)
		assert.Contains(t, stderr, "launch bpfman")
		assert.Empty(t, stdout)
	}

	require.NoError(t, os.WriteFile(bin, []byte("#!/bin/sh\nprintf partial\nprintf rejected >&2\nexit 7\n"), 0o700))
	stdout, _, err := runWholeProgramStdin(t, script)
	require.NoError(t, err)
	assert.Equal(t, "after\n", stdout)

	_, _, err = runWholeProgramStdin(t, "let result <- bpfman program list\nassert $result.exit_code == 7\nassert $result.stdout == \"partial\"\nassert $result.stderr == \"rejected\"\n")
	require.NoError(t, err)
}

func TestScriptRun_DecimalArithmetic(t *testing.T) {
	t.Parallel()
	checkDecimalArithmeticContract(t, runWholeProgramStdin)
}

func checkDecimalArithmeticContract(t *testing.T, run func(*testing.T, string) (string, string, error)) {
	t.Helper()
	t.Run("exact results", func(t *testing.T) {
		stdout, stderr, err := run(t, "let n = 9007199254740993\nprint (-$n) ($n + 0.0) (0.1 + 0.2) (1 / 8) (-5.5 % 3) (1e-400 * 1e400)\n")
		require.NoError(t, err, stderr)
		assert.Equal(t, "-9007199254740993 9007199254740993 0.3 0.125 -2.5 1\n", stdout)
	})
	t.Run("word spelling and typed rendering", func(t *testing.T) {
		stdout, stderr, err := run(t, `let n = 1.00e+2
print 1.00e+2 $n "${n}"
let zero = -0.0
print $zero
let one = 1.0
print (u32le $one) (u32le (1.0)) (u32le 0x1)
print (1.00e+2)
let parsed = (decimal "4.20e+1")
print ($parsed + 1)
assert not-empty 1e-400
assert not (not-empty -0.000)
`)
		require.NoError(t, err, stderr)
		assert.Equal(t, "1.00e+2 100 100\n0\n01000000 01000000 01000000\n100\n43\n", stdout)
	})
	t.Run("negated zero in integer builtins", func(t *testing.T) {
		stdout, stderr, err := run(t, "print (u32le (- (0.0))) (u64le (- (-0e2)))\nlet xs = range (- (0.0))\nassert not (not-empty $xs)\n")
		require.NoError(t, err, stderr)
		assert.Equal(t, "00000000 0000000000000000\n", stdout)
	})
	t.Run("numeric bounds", func(t *testing.T) {
		for _, program := range []string{
			"let n = 0e4097",
			"let n = 1e4096 * 10",
			"let n = 1e-4096 / 10",
			"let n = " + strings.Repeat("9", 4097),
		} {
			_, stderr, err := run(t, program+"\n")
			require.Error(t, err)
			assert.Contains(t, stderr, "exceeds the representable range")
		}
	})
	t.Run("explicit conversion", func(t *testing.T) {
		for _, tc := range []struct{ argument, diagnostic string }{
			{`" 42"`, "invalid or out-of-range number"},
			{`"0042"`, "invalid or out-of-range number"},
			{`(42)`, "expected a string"},
		} {
			_, stderr, err := run(t, "print (decimal "+tc.argument+")\n")
			require.Error(t, err)
			assert.Contains(t, stderr, tc.diagnostic)
		}
	})
	t.Run("repeating quotient", func(t *testing.T) {
		_, stderr, err := run(t, "print (1 / 3)\n")
		require.Error(t, err)
		assert.Contains(t, stderr, "no exact finite decimal result")
	})
	t.Run("dynamic string", func(t *testing.T) {
		_, stderr, err := run(t, "let xs = (jq . '[\"42\"]')\nprint ($xs[0] + 1)\n")
		require.Error(t, err)
		assert.Contains(t, stderr, "not numeric")
	})
}

func TestScriptRun_TypedMatches(t *testing.T) {
	t.Parallel()
	checkTypedMatchesContract(t, runWholeProgramStdin)
}

func checkTypedMatchesContract(t *testing.T, run func(*testing.T, string) (string, string, error)) {
	t.Helper()
	const setup = `let doc = (jq . '{"number":1,"text":"1","flag":true,"word":"true","items":[1,true,null],"record":{"n":1}}')
let items = (jq . '[1.00,true,null]')
let other = (jq . '["1",true,null]')
`
	t.Run("equal values", func(t *testing.T) {
		_, stderr, err := run(t, setup+`let record = (jq . '{"n":1.00}')
assert $doc matches {
    number: 1.00
    text: "1"
    flag: true
    word: "true"
    items: $items
    record: $record
}
`)
		require.NoError(t, err, stderr)
	})
	t.Run("different types", func(t *testing.T) {
		stdout, stderr, err := run(t, setup+`assert $doc matches {
    number: "1"
    text: 1
    flag: "true"
    word: true
    items: $other
}
print after
`)
		require.Error(t, err)
		assert.Equal(t, "after\n", stdout)
		assert.Contains(t, stderr, "5 mismatches")
		assert.Contains(t, stderr, `number: expected "1", got 1`)
		assert.Contains(t, stderr, `text: expected 1, got "1"`)
		assert.Contains(t, stderr, `flag: expected "true", got true`)
		assert.Contains(t, stderr, `word: expected true, got "true"`)
		assert.Contains(t, stderr, `items: expected ["1",true,null], got [1,true,null]`)
	})
	const outcomeSetup = `let outcome <- print hello
let projected = (jq . $outcome)
let wrapped = record {
    result: $outcome
    results: [$outcome]
}
`
	t.Run("outcome fields match plain records", func(t *testing.T) {
		_, stderr, err := run(t, outcomeSetup+`assert $wrapped matches {
    result: $projected
    results: [$projected]
}
let plain = record { result: $projected }
assert $plain matches { result: $outcome }
`)
		require.NoError(t, err, stderr)
	})
	t.Run("outcome field mismatch renders the record", func(t *testing.T) {
		_, stderr, err := run(t, outcomeSetup+`let changed = (jq '.stdout = "wrong"' $outcome)
assert $wrapped matches { results: [$changed] }
`)
		require.Error(t, err)
		assert.Contains(t, stderr, "1 mismatch")
		assert.Contains(t, stderr, `results: expected [{"exit_code":0,"killed":false,"ok":true,"signal":"","stderr":"","stdout":"wrong"}], got [{"exit_code":0,"killed":false,"ok":true,"signal":"","stderr":"","stdout":"hello\n"}]`)
	})
	t.Run("helper returns preserve nested outcomes", func(t *testing.T) {
		_, stderr, err := run(t, `def wrap(x) { return $x }
def no_return() { print done }
let inner <- print hello
let middle <- wrap $inner
let outer <- wrap $middle
let fallback <- no_return
let projected = (jq . $outer)
let doc = record { outcome: $outer }
assert $outer.value.value.stdout == "hello\n"
assert (jq 'has("value")' $fallback) == false
assert $doc matches { outcome: $projected }
`)
		require.NoError(t, err, stderr)
	})
	t.Run("checked helper return exposes its known outcome shape", func(t *testing.T) {
		_, stderr, err := run(t, `def local_outcome() {
    let inner <- print local
    return $inner
}
let outer <- local_outcome
assert $outer.value.stdout == "local\n"
let collected <- foreach n in [1] { local_outcome }
assert $collected.results[0].value.stdout == "local\n"
assert $collected.values[0].stdout == "local\n"
`)
		require.NoError(t, err, stderr)
	})
	t.Run("absent expected value", func(t *testing.T) {
		stdout, stderr, err := run(t, `let doc = (jq . '{"nested":{"n":null},"other":true}')
let absent = (jq empty null)
assert missing $absent
assert $doc matches { nested.n: null }
assert $doc matches {
    nested.n: $absent
    other: false
}
print after
`)
		require.Error(t, err)
		assert.Equal(t, "after\n", stdout)
		assert.Contains(t, stderr, "2 mismatches")
		assert.Contains(t, stderr, "nested.n: expected expression produced no value")
		assert.Contains(t, stderr, "other: expected false, got true")
	})
	t.Run("indexed null is present", func(t *testing.T) {
		_, stderr, err := run(t, `let doc = (jq . '{"items":[null]}')
assert null $doc.items[0]
assert $doc matches { items[0]: null }
`)
		require.NoError(t, err, stderr)
	})
	t.Run("null pattern requires a present field", func(t *testing.T) {
		_, stderr, err := run(t, `let doc = (jq . '{}')
assert $doc matches { n: null }
`)
		require.Error(t, err)
		assert.Contains(t, stderr, "1 mismatch")
		assert.Contains(t, stderr, "n: ")
		assert.Contains(t, stderr, "field")
	})
	t.Run("structured diagnostics use JSON escapes", func(t *testing.T) {
		_, stderr, err := run(t, `let doc = (jq . '{"items":[{"key\u0000":"value\u0000"}]}')
assert $doc matches { items: [] }
`)
		require.Error(t, err)
		assert.Contains(t, stderr, `items: expected [], got [{"key\u0000":"value\u0000"}]`)
	})
}

func TestScriptRun_CollectionMembers(t *testing.T) {
	t.Parallel()
	checkCollectionMembersContract(t, runWholeProgramStdin)
}

func checkCollectionMembersContract(t *testing.T, run func(*testing.T, string) (string, string, error)) {
	t.Helper()
	const setup = "let absent = (jq empty null)\nassert missing $absent\n"
	for _, tc := range []struct {
		name     string
		expr     string
		message  string
		location string
	}{
		{"list", "[42\n    $absent\n]", "list element produced no value", "<stdin>:4:5"},
		{"record", "record {\n    n: $absent\n}", `record field "n" produced no value`, "<stdin>:4:8"},
	} {
		t.Run(tc.name, func(t *testing.T) {
			_, stderr, err := run(t, setup+"let data = "+tc.expr+"\n")
			require.Error(t, err)
			assert.Contains(t, stderr, tc.message)
			assert.Contains(t, stderr, tc.location)
		})
	}
	t.Run("explicit null", func(t *testing.T) {
		stdout, stderr, err := run(t, setup+`let explicit = (jq . $absent)
let items = [$explicit]
let data = record { items: $items
    n: null
}
assert null $data.items[0]
assert null $data.n
assert $data matches { items[0]: null
    n: null
}
print (jq 'tojson' $data)
`)
		require.NoError(t, err, stderr)
		assert.Equal(t, `{"items":[null],"n":null}`+"\n", stdout)
	})
}

func TestScriptRun_DefinitionReturns(t *testing.T) {
	t.Parallel()
	checkDefinitionReturnsContract(t, runWholeProgramStdin)
}

func checkDefinitionReturnsContract(t *testing.T, run func(*testing.T, string) (string, string, error)) {
	t.Helper()
	_, stderr, err := run(t, `def absent() { return (jq empty null) }
def explicit_null() { return null }
def fallback() { let unused = 1 }
let a <- absent
let n <- explicit_null
let f <- fallback
assert $a.ok
assert missing $a.value
assert null $n.value
assert $f.ok
assert (jq 'has("value")' $f) == false
guard ga <- absent
guard gn <- explicit_null
guard gf <- fallback
assert missing $ga
assert null $gn
assert $gf.ok
let ca <- foreach i in [1] { absent }
let cn <- foreach i in [1] { explicit_null }
let cf <- foreach i in [1] { fallback }
assert missing $ca.results[0].value
assert null $cn.results[0].value
assert (jq 'has("value")' $cf.results[0]) == false
assert null $ca.values[0]
assert null $cn.values[0]
assert $cf.values[0].ok
guard gca <- foreach i in [1] { absent }
guard gcn <- foreach i in [1] { explicit_null }
guard gcf <- foreach i in [1] { fallback }
assert null $gca[0]
assert null $gcn[0]
assert $gcf[0].ok
def absent_from(x) { return (jq empty $x) }
let threaded = "null" |> absent_from
assert missing $threaded
`)
	require.NoError(t, err, stderr)
}
