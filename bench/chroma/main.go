// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-License-Identifier: MIT OR Apache-2.0

// Measures Chroma's speed on a corpus, as bench/src/main.rs does for
// rubricator, syntect and tree-sitter.
//
// Usage: go run . LANGUAGE DIR EXTENSIONS [ROUNDS]
//
// LANGUAGE is python, latex, c, go or javascript; EXTENSIONS are separated
// by commas. All files under DIR with one of the extensions (and valid
// UTF-8) are read into memory first, in the order of their paths; each round
// processes all of them, and the fastest round counts. Chroma gets each file
// whole: "tokens" goes through the tokens of its lexer (adjacent tokens of
// the same type joined, as Chroma's formatters get them and as rubricator
// joins them), "highlight" also looks up each token's style (the style
// "github"). Prints a line per mode: its name, MiB/s, the pieces of output
// and the peak memory of the process beyond the files read (KiB: Linux's
// VmHWM less VmRSS after reading them and a garbage collection), separated
// by tabs. With BENCH_ONLY set to a name, only
// that mode runs, which the peak memory needs: it only grows.
package main

import (
	"fmt"
	"io/fs"
	"os"
	"path/filepath"
	"runtime"
	"runtime/debug"
	"slices"
	"strconv"
	"strings"
	"time"
	"unicode/utf8"

	"github.com/alecthomas/chroma/v2"
	"github.com/alecthomas/chroma/v2/lexers"
	"github.com/alecthomas/chroma/v2/styles"
)

var names = map[string]string{
	"python":     "python",
	"latex":      "tex",
	"c":          "c",
	"go":         "go",
	"javascript": "javascript",
}

func files(dir string, extensions []string) []string {
	var codes []string
	err := filepath.WalkDir(dir, func(path string, d fs.DirEntry, err error) error {
		if err != nil || d.IsDir() {
			return nil
		}
		if !slices.Contains(extensions, strings.TrimPrefix(filepath.Ext(path), ".")) {
			return nil
		}
		data, err := os.ReadFile(path)
		if err == nil && utf8.Valid(data) {
			codes = append(codes, string(data))
		}
		return nil
	})
	if err != nil {
		panic(err)
	}
	return codes
}

// statusKiB is a figure of Linux's /proc/self/status (VmRSS: the memory of
// the process now, VmHWM: its peak so far), in KiB.
func statusKiB(key string) int {
	status, err := os.ReadFile("/proc/self/status")
	if err != nil {
		return 0
	}
	for _, line := range strings.Split(string(status), "\n") {
		if rest, ok := strings.CutPrefix(line, key); ok {
			n, _ := strconv.Atoi(strings.TrimSpace(strings.TrimSuffix(strings.TrimSpace(rest), "kB")))
			return n
		}
	}
	return 0
}

// measure returns the fastest of rounds runs of f over all codes, and the
// pieces of output of the last.
func measure(rounds int, codes []string, f func(string) int) (time.Duration, int) {
	best := time.Duration(1<<63 - 1)
	pieces := 0
	for range rounds {
		start := time.Now()
		pieces = 0
		for _, code := range codes {
			pieces += f(code)
		}
		best = min(best, time.Since(start))
	}
	return best, pieces
}

func main() {
	if len(os.Args) < 4 {
		fmt.Fprintln(os.Stderr, "usage: chroma-bench LANGUAGE DIR EXTENSIONS [ROUNDS]")
		os.Exit(2)
	}
	language, dir, extensions := os.Args[1], os.Args[2], strings.Split(os.Args[3], ",")
	rounds := 3
	if len(os.Args) > 4 {
		if r, err := strconv.Atoi(os.Args[4]); err == nil {
			rounds = r
		}
	}
	lexer := lexers.Get(names[language])
	if lexer == nil {
		fmt.Fprintln(os.Stderr, "no Chroma lexer for", language)
		os.Exit(2)
	}
	lexer = chroma.Coalesce(lexer)
	codes := files(dir, extensions)
	bytes := 0
	for _, code := range codes {
		bytes += len(code)
	}
	mib := float64(bytes) / (1 << 20)
	fmt.Fprintf(os.Stderr, "%s: %d files, %d bytes (%.1f MiB), best of %d rounds\n", language, len(codes), bytes, mib, rounds)
	// What reading the files left goes back to the system.
	runtime.GC()
	debug.FreeOSMemory()
	base := statusKiB("VmRSS:")
	report := func(name string, d time.Duration, n int) {
		fmt.Printf("%s\t%.2f\t%d\t%d\n", name, mib/d.Seconds(), n, statusKiB("VmHWM:")-base)
	}
	only := os.Getenv("BENCH_ONLY")
	wanted := func(name string) bool { return only == "" || only == name }
	tokens := func(code string, each func(chroma.Token)) int {
		it, err := lexer.Tokenise(nil, code)
		if err != nil {
			panic(err)
		}
		n := 0
		for t := it(); t != chroma.EOF; t = it() {
			each(t)
			n++
		}
		return n
	}
	if wanted("chroma tokens") {
		d, n := measure(rounds, codes, func(code string) int { return tokens(code, func(chroma.Token) {}) })
		report("chroma tokens", d, n)
	}
	if wanted("chroma highlight") {
		style := styles.Get("github")
		var sink chroma.StyleEntry
		d, n := measure(rounds, codes, func(code string) int {
			return tokens(code, func(t chroma.Token) { sink = style.Get(t.Type) })
		})
		_ = sink
		report("chroma highlight", d, n)
	}
}
