package main

import (
	"fmt"
	safetyweb "github.com/paullepoulpe/safety-web"
	"github.com/paullepoulpe/tsqr"
)

func main() {
	engine := safetyweb.Engine()
	file := tsqr.Parse("/page.ts", "document.write(value)")
	for _, f := range engine.Scan(file, nil).Findings {
		fmt.Println(f.Help)
	}
}
