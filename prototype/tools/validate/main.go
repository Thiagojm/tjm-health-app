// Command validate checks the structured data of the personal health record.
//
// Usage (from the repository root):
//
//	go run ./tools/validate [-root .] [-person <id>]
//
// It never modifies files. Exit code 0 means no violations, 1 means violations
// were found, 2 means the tool itself could not run.
package main

import (
	"bufio"
	"encoding/csv"
	"errors"
	"flag"
	"fmt"
	"io"
	"os"
	"path/filepath"
	"regexp"
	"sort"
	"strconv"
	"strings"
	"time"
)

// Violation is one problem found in a file.
type Violation struct {
	Path string // slash-separated, relative to the root
	Line int    // 1-based; 0 when not tied to a line
	Msg  string
}

func (v Violation) String() string {
	if v.Line > 0 {
		return fmt.Sprintf("%s:%d: %s", v.Path, v.Line, v.Msg)
	}
	return fmt.Sprintf("%s: %s", v.Path, v.Msg)
}

const utf8BOM = "\xef\xbb\xbf"

var (
	analytesHeader     = []string{"id", "label_pt", "synonyms", "default_unit", "panel", "loinc"}
	metricsHeader      = []string{"id", "label_pt", "default_unit"}
	labResultsHeader   = []string{"date", "analyte_id", "analyte_label", "value", "unit", "ref_low", "ref_high", "ref_text", "flag", "value_converted", "unit_converted", "lab", "source_file", "notes"}
	measurementsHeader = []string{"date", "metric", "value", "unit", "context", "source", "notes"}

	idRe        = regexp.MustCompile(`^[a-z0-9_]+$`)
	personIDRe  = regexp.MustCompile(`^[a-z0-9-]+$`)
	eventNameRe = regexp.MustCompile(`^(\d{4}-\d{2}-\d{2})_[a-z0-9-]+\.md$`)

	// event folder (relative to the person folder) -> required frontmatter type
	eventDirs = []struct{ dir, typ string }{
		{"exams/labs", "lab"},
		{"exams/imaging", "imaging"},
		{"exams/other", "other-exam"},
		{"visits", "visit"},
	}
)

func main() {
	root := flag.String("root", ".", "repository root")
	person := flag.String("person", "", "validate only this person id")
	flag.Parse()

	vs, err := Validate(*root, *person)
	if err != nil {
		fmt.Fprintln(os.Stderr, "validate:", err)
		os.Exit(2)
	}
	for _, v := range vs {
		fmt.Println(v)
	}
	fmt.Printf("%d violation(s)\n", len(vs))
	if len(vs) > 0 {
		os.Exit(1)
	}
}

// checker accumulates violations for one run.
type checker struct {
	root string
	vs   []Violation
}

func (c *checker) add(abs string, line int, format string, args ...any) {
	rel, err := filepath.Rel(c.root, abs)
	if err != nil {
		rel = abs
	}
	c.vs = append(c.vs, Violation{Path: filepath.ToSlash(rel), Line: line, Msg: fmt.Sprintf(format, args...)})
}

// Validate checks the tree under root. person restricts the check to one
// people/<id> folder when non-empty. The returned error is reserved for
// conditions that prevent validation from running at all.
func Validate(root, person string) ([]Violation, error) {
	c := &checker{root: root}

	analytes := c.loadReference(filepath.Join(root, "reference", "analytes.csv"), analytesHeader)
	metrics := c.loadReference(filepath.Join(root, "reference", "metrics.csv"), metricsHeader)

	peopleDir := filepath.Join(root, "people")
	entries, err := os.ReadDir(peopleDir)
	if err != nil {
		return nil, fmt.Errorf("reading %s: %w", peopleDir, err)
	}
	found := false
	for _, e := range entries {
		if !e.IsDir() || (person != "" && e.Name() != person) {
			continue
		}
		found = true
		pdir := filepath.Join(peopleDir, e.Name())
		if !personIDRe.MatchString(e.Name()) {
			c.add(pdir, 0, "person id must be lowercase ASCII kebab-case")
		}
		c.checkLabResults(pdir, analytes)
		c.checkMeasurements(pdir, metrics)
		c.checkEvents(pdir)
	}
	if person != "" && !found {
		return nil, fmt.Errorf("person %q not found under %s", person, peopleDir)
	}

	sort.SliceStable(c.vs, func(i, j int) bool {
		if c.vs[i].Path != c.vs[j].Path {
			return c.vs[i].Path < c.vs[j].Path
		}
		return c.vs[i].Line < c.vs[j].Line
	})
	return c.vs, nil
}

// ---------- CSV helpers ----------

type csvRow struct {
	line   int
	fields []string
}

// readCSV reads a CSV file, checks its header, and returns the data rows that
// have the right number of fields. ok is false when the file is missing or
// unusable; missing files are reported only when required is true.
func (c *checker) readCSV(path string, header []string, required bool) (rows []csvRow, ok bool) {
	f, err := os.Open(path)
	if err != nil {
		if errors.Is(err, os.ErrNotExist) {
			if required {
				c.add(path, 0, "required file is missing")
			}
			return nil, false
		}
		c.add(path, 0, "cannot open: %v", err)
		return nil, false
	}
	defer f.Close()

	r := csv.NewReader(bufio.NewReader(f))
	r.FieldsPerRecord = -1
	got, err := r.Read()
	if err != nil {
		c.add(path, 1, "cannot read header: %v", err)
		return nil, false
	}
	if len(got) > 0 {
		got[0] = strings.TrimPrefix(got[0], utf8BOM)
	}
	if strings.Join(got, ",") != strings.Join(header, ",") {
		c.add(path, 1, "header must be %q", strings.Join(header, ","))
		return nil, false
	}
	for {
		rec, err := r.Read()
		if err == io.EOF {
			break
		}
		line, _ := r.FieldPos(0)
		if err != nil {
			c.add(path, line, "CSV parse error: %v", err)
			return rows, true
		}
		if len(rec) != len(header) {
			c.add(path, line, "expected %d fields, got %d", len(header), len(rec))
			continue
		}
		rows = append(rows, csvRow{line: line, fields: rec})
	}
	return rows, true
}

func (c *checker) loadReference(path string, header []string) map[string]bool {
	ids := map[string]bool{}
	rows, _ := c.readCSV(path, header, true)
	for _, row := range rows {
		id := row.fields[0]
		switch {
		case !idRe.MatchString(id):
			c.add(path, row.line, "id %q must match %s", id, idRe)
		case ids[id]:
			c.add(path, row.line, "duplicate id %q", id)
		}
		ids[id] = true
	}
	return ids
}

func validDate(s string) bool {
	if len(s) != 10 {
		return false
	}
	_, err := time.Parse("2006-01-02", s)
	return err == nil
}

func isNumber(s string) bool {
	_, err := strconv.ParseFloat(s, 64)
	return err == nil
}

func fileExists(path string) bool {
	st, err := os.Stat(path)
	return err == nil && !st.IsDir()
}

// ---------- lab-results.csv ----------

func (c *checker) checkLabResults(pdir string, analytes map[string]bool) {
	path := filepath.Join(pdir, "exams", "labs", "lab-results.csv")
	rows, _ := c.readCSV(path, labResultsHeader, false)
	seen := map[string]int{}
	for _, row := range rows {
		f := row.fields
		date, aid, label, value := f[0], f[1], f[2], f[3]
		refLow, refHigh, flg := f[5], f[6], f[8]
		vConv, uConv, src, notes := f[9], f[10], f[12], f[13]
		ln := row.line

		if !validDate(date) {
			c.add(path, ln, "invalid date %q (want YYYY-MM-DD)", date)
		}
		if aid == "" {
			c.add(path, ln, "analyte_id is required")
		} else if !analytes[aid] {
			c.add(path, ln, "analyte_id %q is not in reference/analytes.csv", aid)
		}
		if label == "" {
			c.add(path, ln, "analyte_label is required")
		}
		switch {
		case strings.Contains(value, "(?)"):
			c.add(path, ln, "value must not contain (?); resolve it or leave value empty with notes starting with (?)")
		case value == "" && !strings.HasPrefix(notes, "(?)"):
			c.add(path, ln, "value is required (empty only when notes start with (?))")
		}
		if refLow != "" && !isNumber(refLow) {
			c.add(path, ln, "ref_low %q is not a number", refLow)
		}
		if refHigh != "" && !isNumber(refHigh) {
			c.add(path, ln, "ref_high %q is not a number", refHigh)
		}
		if flg != "" && flg != "H" && flg != "L" && flg != "A" {
			c.add(path, ln, "flag %q must be H, L, A or empty", flg)
		}
		if (vConv == "") != (uConv == "") {
			c.add(path, ln, "value_converted and unit_converted must be both filled or both empty")
		}
		if src == "" {
			c.add(path, ln, "source_file is required")
		} else {
			if !fileExists(filepath.Join(pdir, filepath.FromSlash(src))) {
				c.add(path, ln, "source_file %q does not exist", src)
			}
			if m := eventNameRe.FindStringSubmatch(filepath.Base(src)); m != nil && validDate(date) && m[1] != date {
				c.add(path, ln, "date %s differs from source_file date %s", date, m[1])
			}
		}
		key := date + "\x00" + aid + "\x00" + src
		if first, dup := seen[key]; dup {
			c.add(path, ln, "duplicate (date, analyte_id, source_file); first at line %d", first)
		} else {
			seen[key] = ln
		}
	}
}

// ---------- measurements.csv ----------

func (c *checker) checkMeasurements(pdir string, metrics map[string]bool) {
	path := filepath.Join(pdir, "measurements.csv")
	rows, _ := c.readCSV(path, measurementsHeader, false)
	seen := map[string]int{}
	for _, row := range rows {
		f := row.fields
		date, metric, value, ctx := f[0], f[1], f[2], f[4]
		ln := row.line
		if !validDate(date) {
			c.add(path, ln, "invalid date %q (want YYYY-MM-DD)", date)
		}
		if metric == "" {
			c.add(path, ln, "metric is required")
		} else if !metrics[metric] {
			c.add(path, ln, "metric %q is not in reference/metrics.csv", metric)
		}
		if !isNumber(value) {
			c.add(path, ln, "value %q is not a number", value)
		}
		key := date + "\x00" + metric + "\x00" + ctx
		if first, dup := seen[key]; dup {
			c.add(path, ln, "duplicate (date, metric, context); first at line %d", first)
		} else {
			seen[key] = ln
		}
	}
}

// ---------- event files and frontmatter ----------

type fmField struct {
	line   int
	value  string   // scalar value ("" for lists)
	list   []string // list items
	isList bool
}

func (c *checker) checkEvents(pdir string) {
	for _, ed := range eventDirs {
		dir := filepath.Join(pdir, filepath.FromSlash(ed.dir))
		entries, err := os.ReadDir(dir)
		if err != nil {
			continue // folder is optional
		}
		for _, e := range entries {
			if e.IsDir() || !strings.HasSuffix(e.Name(), ".md") {
				continue
			}
			c.checkEvent(pdir, filepath.Join(dir, e.Name()), ed.typ)
		}
	}
}

func (c *checker) checkEvent(pdir, path, wantType string) {
	name := filepath.Base(path)
	m := eventNameRe.FindStringSubmatch(name)
	if m == nil {
		c.add(path, 0, "file name must match YYYY-MM-DD_<kebab-desc>.md")
	}
	fm, ok := c.parseFrontmatter(path)
	if !ok {
		return
	}
	for _, key := range []string{"type", "date", "title"} {
		f, present := fm[key]
		if !present || (!f.isList && strings.TrimSpace(f.value) == "") {
			c.add(path, 1, "frontmatter key %q is required", key)
		}
	}
	if f, present := fm["type"]; present && f.value != "" && f.value != wantType {
		c.add(path, f.line, "type %q does not match folder (want %q)", f.value, wantType)
	}
	if f, present := fm["date"]; present && f.value != "" {
		if !validDate(f.value) {
			c.add(path, f.line, "invalid date %q (want YYYY-MM-DD)", f.value)
		} else if m != nil && m[1] != f.value {
			c.add(path, f.line, "date %s differs from file name date %s", f.value, m[1])
		}
	}
	if f, present := fm["attachments"]; present {
		items := f.list
		if !f.isList && f.value != "" {
			items = []string{f.value}
		}
		for _, a := range items {
			if !fileExists(filepath.Join(pdir, filepath.FromSlash(a))) {
				c.add(path, f.line, "attachment %q does not exist", a)
			}
		}
	}
}

// parseFrontmatter reads the YAML subset used by the templates: flat
// "key: value" pairs, inline lists "[a, b]" and block lists "- item".
func (c *checker) parseFrontmatter(path string) (map[string]*fmField, bool) {
	data, err := os.ReadFile(path)
	if err != nil {
		c.add(path, 0, "cannot read: %v", err)
		return nil, false
	}
	text := strings.ReplaceAll(strings.TrimPrefix(string(data), utf8BOM), "\r\n", "\n")
	lines := strings.Split(text, "\n")
	if len(lines) == 0 || strings.TrimSpace(lines[0]) != "---" {
		c.add(path, 1, "missing YAML frontmatter (file must start with ---)")
		return nil, false
	}
	fm := map[string]*fmField{}
	var last *fmField
	for i := 1; i < len(lines); i++ {
		ln := i + 1
		raw := lines[i]
		t := strings.TrimSpace(raw)
		if t == "---" {
			return fm, true
		}
		if t == "" || strings.HasPrefix(t, "#") {
			continue
		}
		if strings.HasPrefix(t, "- ") || t == "-" {
			if last == nil || !last.isList {
				c.add(path, ln, "list item without a list key")
				continue
			}
			last.list = append(last.list, unquote(strings.TrimSpace(strings.TrimPrefix(t, "-"))))
			continue
		}
		key, val, found := strings.Cut(t, ":")
		if !found || raw != strings.TrimLeft(raw, " \t") {
			c.add(path, ln, "unsupported frontmatter line %q", t)
			last = nil
			continue
		}
		key = strings.TrimSpace(key)
		val = stripComment(strings.TrimSpace(val))
		f := &fmField{line: ln}
		switch {
		case val == "":
			f.isList = true // block list follows (or empty value)
		case strings.HasPrefix(val, "[") && strings.HasSuffix(val, "]"):
			f.isList = true
			for _, it := range strings.Split(strings.TrimSuffix(strings.TrimPrefix(val, "["), "]"), ",") {
				if it = unquote(strings.TrimSpace(it)); it != "" {
					f.list = append(f.list, it)
				}
			}
		default:
			f.value = unquote(val)
		}
		if _, dup := fm[key]; dup {
			c.add(path, ln, "duplicate frontmatter key %q", key)
		}
		fm[key] = f
		last = f
	}
	c.add(path, 1, "frontmatter is not closed with ---")
	return nil, false
}

func stripComment(s string) string {
	if strings.HasPrefix(s, `"`) || strings.HasPrefix(s, `'`) {
		return s
	}
	if i := strings.Index(s, " #"); i >= 0 {
		return strings.TrimSpace(s[:i])
	}
	return s
}

func unquote(s string) string {
	if len(s) >= 2 && (s[0] == '"' && s[len(s)-1] == '"' || s[0] == '\'' && s[len(s)-1] == '\'') {
		return s[1 : len(s)-1]
	}
	return s
}
