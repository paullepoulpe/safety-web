// Command safety-web reports browser APIs that turn strings into code,
// markup or navigation.
package main

import (
	"github.com/paullepoulpe/safety-web"
	q "github.com/paullepoulpe/tsqr"
	"github.com/paullepoulpe/tsqr/console"
)

func main() {
	console.Run(func(_ bool) (*q.Engine, error) { return safetyweb.Engine(), nil })
}
