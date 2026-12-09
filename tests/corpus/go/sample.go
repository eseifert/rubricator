// Package sample tries the corners of Go's syntax.
package sample

import (
	"fmt"
	str "strings"
)

/* A block comment
   over two lines. */
type Shape interface {
	Area() float64
}

type point struct{ x, y int }

const (
	big   = 1 << 62
	hex   = 0xFF_FF
	oct   = 0o755
	bin   = 0b1010
	float = 1.5e-3
	imag  = 2i
	r     = 'x'
	esc   = '\n'
	uni   = 'é'
)

var raw = `a raw
string`

func (p *point) Move(dx, dy int) (int, error) {
	if p == nil {
		return 0, fmt.Errorf("nil point: %v", p)
	}
	p.x += dx
	p.y -= dy
	for i := range 10 {
		switch {
		case i%2 == 0:
			continue
		default:
			goto done
		}
	}
done:
	ch := make(chan<- int, 3)
	go func() { defer close(ch) }()
	select {}
	_ = str.ToUpper("é\t\"quoted\"")
	return len([]byte{1, 2}), nil
}

func Map[T any, U comparable](xs []T, f func(T) U) map[U]struct{} {
	m := map[U]struct{}{}
	for _, x := range xs {
		m[f(x)] = struct{}{}
	}
	return m
}
