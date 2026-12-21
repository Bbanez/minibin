package main

import (
	"fmt"
	"sort"
	"strings"

	"github.com/bbanez/minibin/src/utils"
)

func GenerateGoStringTemplates() {
	fs := utils.NewFS(nil)
	tree, err := fs.FileTree(
		[]string{"string_templates"},
		[]string{},
	)
	if err != nil {
		panic(err)
	}
	rsModImports := ""
	for _, file := range tree.Items {
		data := fs.ReadString("string_templates", file.RelPath)
		if data.Error != nil {
			panic(data.Error)
		}
		vars := utils.KeepUniqueStrings(
			utils.AllTextBetween(data.Value, "{{.", "}}"),
		)
		sort.Strings(vars)
		fileName := strings.ReplaceAll(
			strings.ReplaceAll(file.RelPath, "/", "_"),
			".",
			"_",
		) + ".go"
		rsFileName := strings.ReplaceAll(
			strings.ReplaceAll(file.RelPath, "/", "_"),
			".",
			"_",
		)
		rsModImports += "pub mod " + rsFileName + ";\n"
		rsFileName += ".rs"
		fnName := strings.Replace(
			utils.ToPascalCase(strings.Replace(fileName, ".go", "", 1)),
			"StringTemplates",
			"",
			1,
		)
		rsFnName := strings.Replace(
			utils.ToSnakeCase(strings.Replace(rsFileName, ".rs", "", 1)),
			"StringTemplates",
			"",
			1,
		)
		fn := "package string_templates\n\n" +
			"func " + fnName + "(\n"
		rsFn := "pub fn " + rsFnName + "(\n"
		mutatedData := strings.TrimSuffix(data.Value, "\n")
		rsMutatedData := strings.ReplaceAll(
			strings.TrimSuffix(data.Value, "\n"),
			"#",
			"\"# + \"#\" + r#\"",
		)
		for _, k := range vars {
			mutatedData = strings.ReplaceAll(mutatedData, "{{."+k+"}}", "` + "+k+" + `")
			rsK := utils.ToSnakeCase(k)
			if rsK == "type" {
				rsK = "r#type"
			}
			rsMutatedData = strings.ReplaceAll(
				rsMutatedData,
				"{{."+k+"}}",
				"\"# + "+rsK+" + r#\"",
			)
			fn += "    " + k + " string,\n"
			rsFn += "    " + rsK + ": &str,\n"
		}
		fn += ") string {\n" +
			"    return `" + mutatedData +
			"`\n}\n"
		rsFn += ") -> String {\n" +
			"    r#\"" + rsMutatedData +
			"\"#\n}\n"
		rsFn = strings.Replace(rsFn, "\"#", "\"#.to_string()", 1)
		fs.Write([]byte(fn), "src", "string_templates", fileName).Unwrap()
		fs.Write([]byte(rsFn), "src", "string_templates", rsFileName).Unwrap()
	}
	fs.Write([]byte(rsModImports), "src", "string_templates", "mod.rs").Unwrap()
}
