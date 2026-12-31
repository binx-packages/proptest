// The same work as speed.bx, with testing/quick of Go's standard library. It
// doesn't make an input smaller, so that part has no line.
package main

import (
	"fmt"
	"math/rand"
	"reflect"
	"slices"
	"testing/quick"
	"time"
)

const cases = 100_000

func perCase(what string, rule any, values func([]reflect.Value, *rand.Rand)) {
	start := time.Now()
	config := &quick.Config{MaxCount: cases, Rand: rand.New(rand.NewSource(1)), Values: values}
	if err := quick.Check(rule, config); err != nil {
		panic(err)
	}
	fmt.Printf("%s (ns an input)|Go|%d|0\n", what, time.Since(start).Nanoseconds()/cases)
}

func main() {
	perCase("two numbers", func(a, b int64) bool { return a+b == b+a }, func(out []reflect.Value, r *rand.Rand) {
		out[0] = reflect.ValueOf(r.Int63n(1_000_001))
		out[1] = reflect.ValueOf(r.Int63n(1_000_001))
	})
	perCase("a list of up to 50 numbers, sorted", func(list []int64) bool {
		once := slices.Clone(list)
		slices.Sort(once)
		twice := slices.Clone(once)
		slices.Sort(twice)
		return len(once) == len(list) && slices.Equal(once, twice)
	}, func(out []reflect.Value, r *rand.Rand) {
		list := make([]int64, r.Intn(51))
		for i := range list {
			list[i] = r.Int63n(1_000_001)
		}
		out[0] = reflect.ValueOf(list)
	})
	perCase("a text of up to 50 letters", func(text string) bool { return len([]byte(text)) == len(text) },
		func(out []reflect.Value, r *rand.Rand) {
			letters := make([]rune, r.Intn(51))
			for i := range letters {
				letters[i] = rune(r.Intn(0x10ffff))
			}
			out[0] = reflect.ValueOf(string(letters))
		})
}
