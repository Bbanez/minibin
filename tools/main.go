package main

import "github.com/bbanez/minibin/src/utils"

func main() {
	args := utils.GetArgs()
	if args.StringTemplates {
		GenerateGoStringTemplates()
	} else if args.ProjectBuild {
		BuildProject(args)
	} else {
		args.PrintHelp(true)
		panic(
			"Invalid arguments combination provided.",
		)
	}

}
