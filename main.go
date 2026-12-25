package main

import (
	"github.com/bbanez/minibin/src/tools"
	"github.com/bbanez/minibin/src/utils"
)

func main() {
	args := utils.GetArgs()
	if args.Clear {
		tools.ClearOutput(args)
	} else if len(args.Input) > 0 && len(args.Output) > 0 && args.Lang != "" {
		tools.Generate(args)
	} else {
		args.PrintHelp(false)
		panic(
			"Invalid arguments combination provided.",
		)
	}
}
