package main

import (
	"io/fs"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

const (
	labCSV  = "people/ana/exams/labs/lab-results.csv"
	measCSV = "people/ana/measurements.csv"
	labMD   = "people/ana/exams/labs/2026-01-10_lab-check-up.md"
	imgMD   = "people/ana/exams/imaging/2026-02-01_us-abdomen.md"
)

// copyValid copies testdata/valid into a temp dir and returns its path.
func copyValid(t *testing.T) string {
	t.Helper()
	dst := t.TempDir()
	src := filepath.Join("testdata", "valid")
	err := filepath.WalkDir(src, func(p string, d fs.DirEntry, err error) error {
		if err != nil {
			return err
		}
		rel, _ := filepath.Rel(src, p)
		target := filepath.Join(dst, rel)
		if d.IsDir() {
			return os.MkdirAll(target, 0o755)
		}
		b, err := os.ReadFile(p)
		if err != nil {
			return err
		}
		return os.WriteFile(target, b, 0o644)
	})
	if err != nil {
		t.Fatal(err)
	}
	return dst
}

func replaceIn(t *testing.T, root, rel, old, new string) {
	t.Helper()
	p := filepath.Join(root, filepath.FromSlash(rel))
	b, err := os.ReadFile(p)
	if err != nil {
		t.Fatal(err)
	}
	s := strings.ReplaceAll(string(b), "\r\n", "\n")
	if !strings.Contains(s, old) {
		t.Fatalf("%s does not contain %q", rel, old)
	}
	if err := os.WriteFile(p, []byte(strings.Replace(s, old, new, 1)), 0o644); err != nil {
		t.Fatal(err)
	}
}

func appendTo(t *testing.T, root, rel, text string) {
	t.Helper()
	f, err := os.OpenFile(filepath.Join(root, filepath.FromSlash(rel)), os.O_APPEND|os.O_WRONLY, 0)
	if err != nil {
		t.Fatal(err)
	}
	defer f.Close()
	if _, err := f.WriteString(text); err != nil {
		t.Fatal(err)
	}
}

func TestValidTree(t *testing.T) {
	vs, err := Validate(filepath.Join("testdata", "valid"), "")
	if err != nil {
		t.Fatal(err)
	}
	if len(vs) != 0 {
		t.Fatalf("expected no violations, got %v", vs)
	}
}

func TestUnresolvedValueAllowedWithNote(t *testing.T) {
	root := copyValid(t)
	replaceIn(t, root, labCSV,
		"Hemoglobina,13.5,g/dL,12,16,,,,,Lab X,exams/labs/2026-01-10_lab-check-up.md,\n",
		"Hemoglobina,,g/dL,12,16,,,,,Lab X,exams/labs/2026-01-10_lab-check-up.md,(?) ilegível no laudo\n")
	vs, err := Validate(root, "")
	if err != nil || len(vs) != 0 {
		t.Fatalf("err=%v vs=%v", err, vs)
	}
}

func TestBrokenCases(t *testing.T) {
	cases := []struct {
		name   string
		mutate func(t *testing.T, root string)
		path   string // expected violation path
		want   string // substring of the message
	}{
		{"lab bad date", func(t *testing.T, r string) {
			replaceIn(t, r, labCSV, "2026-01-10,hemoglobin", "2026-13-10,hemoglobin")
		}, labCSV, "invalid date"},
		{"unknown analyte", func(t *testing.T, r string) {
			replaceIn(t, r, labCSV, ",hemoglobin,", ",hemoglobina,")
		}, labCSV, "not in reference/analytes.csv"},
		{"duplicate lab row", func(t *testing.T, r string) {
			appendTo(t, r, labCSV, "2026-01-10,hemoglobin,Hb,13.6,g/dL,,,,,,,Lab X,exams/labs/2026-01-10_lab-check-up.md,\n")
		}, labCSV, "duplicate (date, analyte_id, source_file)"},
		{"missing source file", func(t *testing.T, r string) {
			replaceIn(t, r, labCSV, "13.5,g/dL,12,16,,,,,Lab X,exams/labs/2026-01-10_lab-check-up.md", "13.5,g/dL,12,16,,,,,Lab X,exams/labs/2026-01-10_lab-outro.md")
		}, labCSV, "does not exist"},
		{"uncertain value", func(t *testing.T, r string) {
			replaceIn(t, r, labCSV, ",13.5,", ",13.5 (?),")
		}, labCSV, "must not contain (?)"},
		{"empty value without note", func(t *testing.T, r string) {
			replaceIn(t, r, labCSV, ",13.5,", ",,")
		}, labCSV, "value is required"},
		{"invalid flag", func(t *testing.T, r string) {
			replaceIn(t, r, labCSV, "desejável\",H,", "desejável\",ALTO,")
		}, labCSV, "flag"},
		{"converted pair", func(t *testing.T, r string) {
			replaceIn(t, r, labCSV, ",3.67,mmol/L,", ",3.67,,")
		}, labCSV, "both filled or both empty"},
		{"non-numeric ref", func(t *testing.T, r string) {
			replaceIn(t, r, labCSV, ",12,16,", ",doze,16,")
		}, labCSV, "ref_low"},
		{"date differs from source", func(t *testing.T, r string) {
			replaceIn(t, r, labCSV, "2026-01-10,hemoglobin", "2026-01-11,hemoglobin")
		}, labCSV, "differs from source_file date"},
		{"wrong lab header", func(t *testing.T, r string) {
			replaceIn(t, r, labCSV, "date,analyte_id,", "data,analyte_id,")
		}, labCSV, "header must be"},
		{"wrong field count", func(t *testing.T, r string) {
			appendTo(t, r, labCSV, "2026-01-10,hemoglobin\n")
		}, labCSV, "expected 14 fields"},
		{"missing frontmatter key", func(t *testing.T, r string) {
			replaceIn(t, r, imgMD, "title: US abdome total\n", "")
		}, imgMD, `"title" is required`},
		{"no frontmatter", func(t *testing.T, r string) {
			replaceIn(t, r, imgMD, "---\ntype: imaging", "type: imaging")
		}, imgMD, "missing YAML frontmatter"},
		{"date differs from filename", func(t *testing.T, r string) {
			replaceIn(t, r, imgMD, "date: 2026-02-01", "date: 2026-02-02")
		}, imgMD, "differs from file name date"},
		{"type differs from folder", func(t *testing.T, r string) {
			replaceIn(t, r, imgMD, "type: imaging", "type: lab")
		}, imgMD, "does not match folder"},
		{"missing attachment", func(t *testing.T, r string) {
			if err := os.Remove(filepath.Join(r, "people/ana/attachments/2026-02-01_us-abdomen.pdf")); err != nil {
				t.Fatal(err)
			}
		}, imgMD, "attachment"},
		{"missing block-list attachment", func(t *testing.T, r string) {
			replaceIn(t, r, labMD, "  - attachments/2026-01-10_lab-check-up.pdf", "  - attachments/nao-existe.pdf")
		}, labMD, "attachment"},
		{"bad file name", func(t *testing.T, r string) {
			d := filepath.Join(r, "people/ana/exams/imaging")
			if err := os.Rename(filepath.Join(d, "2026-02-01_us-abdomen.md"), filepath.Join(d, "2026-02-01_US Abdome.md")); err != nil {
				t.Fatal(err)
			}
		}, "people/ana/exams/imaging/2026-02-01_US Abdome.md", "file name must match"},
		{"unknown metric", func(t *testing.T, r string) {
			replaceIn(t, r, measCSV, ",weight,", ",peso,")
		}, measCSV, "not in reference/metrics.csv"},
		{"non-numeric measurement", func(t *testing.T, r string) {
			replaceIn(t, r, measCSV, ",61.2,", ",61,2,")
		}, measCSV, "expected 7 fields"},
		{"text measurement", func(t *testing.T, r string) {
			replaceIn(t, r, measCSV, ",61.2,", ",sessenta,")
		}, measCSV, "is not a number"},
		{"duplicate measurement", func(t *testing.T, r string) {
			appendTo(t, r, measCSV, "2026-01-10,weight,61.0,kg,manhã,,\n")
		}, measCSV, "duplicate (date, metric, context)"},
		{"duplicate reference id", func(t *testing.T, r string) {
			appendTo(t, r, "reference/analytes.csv", "ldl_c,Outro,,mg/dL,lipids,\n")
		}, "reference/analytes.csv", "duplicate id"},
		{"bad reference id", func(t *testing.T, r string) {
			appendTo(t, r, "reference/metrics.csv", "Peso-2,Peso,kg\n")
		}, "reference/metrics.csv", "must match"},
	}
	for _, tc := range cases {
		t.Run(tc.name, func(t *testing.T) {
			root := copyValid(t)
			tc.mutate(t, root)
			vs, err := Validate(root, "")
			if err != nil {
				t.Fatal(err)
			}
			if len(vs) != 1 {
				t.Fatalf("expected exactly 1 violation, got %d: %v", len(vs), vs)
			}
			if vs[0].Path != tc.path || !strings.Contains(vs[0].Msg, tc.want) {
				t.Fatalf("got %v; want path %s and message containing %q", vs[0], tc.path, tc.want)
			}
		})
	}
}

func TestUTF8BOMAccepted(t *testing.T) {
	root := copyValid(t)
	replaceIn(t, root, measCSV, "date,metric,", utf8BOM+"date,metric,")
	replaceIn(t, root, imgMD, "---\ntype: imaging", utf8BOM+"---\ntype: imaging")
	vs, err := Validate(root, "")
	if err != nil || len(vs) != 0 {
		t.Fatalf("err=%v vs=%v", err, vs)
	}
}

func TestPersonFilter(t *testing.T) {
	root := copyValid(t)
	replaceIn(t, root, measCSV, ",weight,", ",peso,")
	if err := os.MkdirAll(filepath.Join(root, "people", "bia"), 0o755); err != nil {
		t.Fatal(err)
	}
	vs, err := Validate(root, "bia")
	if err != nil || len(vs) != 0 {
		t.Fatalf("filter to bia: err=%v vs=%v", err, vs)
	}
	if _, err := Validate(root, "nobody"); err == nil {
		t.Fatal("expected error for unknown person")
	}
}
