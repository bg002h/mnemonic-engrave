package main

import (
	"bytes"
	"io"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

// J8: me-preview only creates files. An entry at --out FILE (a file, or a link
// of any kind) is refused with exit 1, before the input is read, and the entry
// is untouched. `--out -` stays stdout.

const existsLine = "me-preview: --out FILE already exists; me-preview writes new files only\n"

// unread fails the test if me-preview reads its input.
type unread struct{ t *testing.T }

func (u unread) Read([]byte) (int, error) {
	u.t.Error("the input was read before the refusal")
	return 0, io.EOF
}

func render(out string, stdin io.Reader) (int, string, string) {
	var stdout, stderr bytes.Buffer
	code := run([]string{"render", "--format", "svg", "--out", out}, stdin, &stdout, &stderr)
	return code, stdout.String(), stderr.String()
}

func onlyEntries(t *testing.T, dir string, want ...string) {
	t.Helper()
	entries, err := os.ReadDir(dir)
	if err != nil {
		t.Fatal(err)
	}
	var got []string
	for _, e := range entries {
		got = append(got, e.Name())
	}
	if strings.Join(got, " ") != strings.Join(want, " ") {
		t.Fatalf("directory holds %q, want %q", got, want)
	}
}

func TestOutExistingFileIsRefused(t *testing.T) {
	dir := t.TempDir()
	out := filepath.Join(dir, "plate.svg")
	if err := os.WriteFile(out, []byte("mine"), 0o644); err != nil {
		t.Fatal(err)
	}
	code, stdout, stderr := render(out, unread{t})
	if code != 1 || stderr != existsLine || stdout != "" {
		t.Fatalf("code %d, stdout %q, stderr %q", code, stdout, stderr)
	}
	if got, err := os.ReadFile(out); err != nil || string(got) != "mine" {
		t.Fatalf("the file changed: %q, %v", got, err)
	}
	onlyEntries(t, dir, "plate.svg")
}

func TestOutExistingLinkIsRefused(t *testing.T) {
	for _, dangling := range []bool{false, true} {
		dir := t.TempDir()
		target := filepath.Join(dir, "target")
		if !dangling {
			if err := os.WriteFile(target, []byte("mine"), 0o600); err != nil {
				t.Fatal(err)
			}
		}
		out := filepath.Join(dir, "plate.svg")
		if err := os.Symlink(target, out); err != nil {
			t.Skip("no symlinks here:", err)
		}
		code, _, stderr := render(out, unread{t})
		if code != 1 || stderr != existsLine {
			t.Fatalf("dangling %v: code %d, stderr %q", dangling, code, stderr)
		}
		if got, err := os.Readlink(out); err != nil || got != target {
			t.Fatalf("dangling %v: the link changed: %q, %v", dangling, got, err)
		}
		got, err := os.ReadFile(target)
		if dangling && !os.IsNotExist(err) {
			t.Fatalf("the link's target was made: %q, %v", got, err)
		}
		if !dangling && string(got) != "mine" {
			t.Fatalf("the link's target changed: %q, %v", got, err)
		}
	}
}

// The write itself creates only: an entry that appears after the first check
// is not replaced either.
func TestWriteOutNeverReplaces(t *testing.T) {
	dir := t.TempDir()
	out := filepath.Join(dir, "plate.svg")
	if err := os.WriteFile(out, []byte("mine"), 0o600); err != nil {
		t.Fatal(err)
	}
	if err := writeOut(out, []byte("<svg/>"), io.Discard); !os.IsExist(err) {
		t.Fatalf("want an exists error, got %v", err)
	}
	if got, err := os.ReadFile(out); err != nil || string(got) != "mine" {
		t.Fatalf("the file changed: %q, %v", got, err)
	}
	onlyEntries(t, dir, "plate.svg")
}

func TestOutNewFileAndStdoutStillWork(t *testing.T) {
	dir := t.TempDir()
	out := filepath.Join(dir, "plate.svg")
	code, stdout, stderr := render(out, strings.NewReader("md1pua7ssqqypfdsssj5qqcy8ppgtcgu79mg9dcdzxlzqpk47lvacm2yu7\n"))
	if code != 0 || !strings.HasPrefix(stdout, "mode ") {
		t.Fatalf("code %d, stdout %q, stderr %q", code, stdout, stderr)
	}
	onlyEntries(t, dir, "plate.svg")
	code, stdout, stderr = render("-", strings.NewReader("md1pua7ssqqypfdsssj5qqcy8ppgtcgu79mg9dcdzxlzqpk47lvacm2yu7\n"))
	if code != 0 || !strings.Contains(stdout, "<svg") {
		t.Fatalf("code %d, stderr %q", code, stderr)
	}
}

func TestLongOutputName(t *testing.T) {
	dir := t.TempDir()
	name := strings.Repeat("p", 246) + ".svg"
	path := filepath.Join(dir, name)
	if err := os.WriteFile(path, []byte("probe"), 0600); err != nil {
		t.Skipf("filesystem cannot store a 250-byte name: %v", err)
	}
	if err := os.Remove(path); err != nil {
		t.Fatal(err)
	}
	if err := writeOut(path, []byte("<svg/>"), io.Discard); err != nil {
		t.Fatal(err)
	}
	onlyEntries(t, dir, name)
}

type createDuringRead struct {
	t   *testing.T
	out string
	io.Reader
}

func (r *createDuringRead) Read(buf []byte) (int, error) {
	if r.out != "" {
		if err := os.WriteFile(r.out, []byte("first"), 0600); err != nil {
			r.t.Fatal(err)
		}
		r.out = ""
	}
	return r.Reader.Read(buf)
}

func TestOutAppearsWhileReading(t *testing.T) {
	dir := t.TempDir()
	path := filepath.Join(dir, "plate.svg")
	input := &createDuringRead{t, path, strings.NewReader("md1pua7ssqqypfdsssj5qqcy8ppgtcgu79mg9dcdzxlzqpk47lvacm2yu7\n")}
	status, stdout, stderr := render(path, input)
	if status != 1 || stderr != existsLine || stdout != "" {
		t.Fatalf("status %d stdout %q stderr %q", status, stdout, stderr)
	}
	if got, err := os.ReadFile(path); err != nil || string(got) != "first" {
		t.Fatalf("contents %q, error %v", got, err)
	}
	onlyEntries(t, dir, "plate.svg")
}

func TestExclusiveFallbackKeepsExistingFile(t *testing.T) {
	dir := t.TempDir()
	path := filepath.Join(dir, "plate.svg")
	if err := os.WriteFile(path, []byte("first"), 0600); err != nil {
		t.Fatal(err)
	}
	if err := createExclusive(path, []byte("second")); !os.IsExist(err) {
		t.Fatalf("expected already exists, got %v", err)
	}
	if got, err := os.ReadFile(path); err != nil || string(got) != "first" {
		t.Fatalf("contents %q, error %v", got, err)
	}
}
