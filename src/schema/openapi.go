package schema

func OpenApiSchemas() []*Schema {
	return []*Schema{
		{
			Name:       "OpenApiObjectSchema",
			PascalName: "OpenApiObjectSchema",
			RPath:      "openapi_object_schema",
			Props: []*SchemaProp{
				{
					Name:     "format",
					GoName:   "Format",
					Typ:      "string",
					Required: false,
				},
				{
					Name:     "typ",
					GoName:   "Typ",
					JsonName: new("type"),
					Typ:      "string",
					Required: false,
				},
				{
					Name:     "description",
					GoName:   "Description",
					JsonName: new("description"),
					Typ:      "string",
					Required: false,
				},
				{
					Name:     "enum",
					GoName:   "Enum",
					Typ:      "string",
					Required: false,
					Array:    true,
				},
				{
					Name:     "ref",
					GoName:   "Ref",
					Typ:      "string",
					Required: false,
					JsonName: new("$ref"),
				},
				{
					Name:     "schema",
					GoName:   "Schema",
					Typ:      "object",
					Ref:      new(".OpenApiObjectSchema"),
					Required: false,
				},
				{
					Name:     "required",
					GoName:   "Required",
					Typ:      "string",
					Required: false,
					Array:    true,
				},
				{
					Name:     "properties",
					GoName:   "Properties",
					Typ:      "hmap",
					HMapTyp:  new("object"),
					Ref:      new(".OpenApiObjectSchema"),
					Required: false,
				},
				{
					Name:     "items",
					GoName:   "Items",
					Typ:      "object",
					Ref:      new(".OpenApiObjectSchema"),
					Required: false,
				},
			},
		},

		{
			Name:       "OpenApiRouteParamType",
			PascalName: "OpenApiRouteParamType",
			RPath:      "openapi_route_param_type",
			Enums: []*SchemaEnum{
				{
					Name:   "PATH",
					Value:  new("path"),
					GoName: "Path",
				},
				{
					Name:   "QUERY",
					Value:  new("query"),
					GoName: "Query",
				},
				{
					Name:   "HEADER",
					Value:  new("header"),
					GoName: "Header",
				},
				{
					Name:   "COOKIE",
					Value:  new("cookie"),
					GoName: "Cookie",
				},
			},
		},

		{
			Name:       "OpenApiRouteParam",
			PascalName: "OpenApiRouteParam",
			RPath:      "openapi_route_param",
			Props: []*SchemaProp{
				{
					Name:     "in",
					GoName:   "In",
					Typ:      "enum",
					Ref:      new(".OpenApiRouteParamType"),
					Required: true,
				},
				{
					Name:     "name",
					GoName:   "Name",
					Typ:      "string",
					Required: true,
				},
				{
					Name:     "description",
					GoName:   "Description",
					Typ:      "string",
					Required: false,
				},
				{
					Name:     "required",
					GoName:   "Required",
					Typ:      "bool",
					Required: true,
				},
				{
					Name:     "schema",
					GoName:   "Schema",
					Typ:      "object",
					Ref:      new(".OpenApiObjectSchema"),
					Required: false,
				},
			},
		},

		{
			Name:       "OpenApiRouteRequestBody",
			PascalName: "OpenApiRouteRequestBody",
			RPath:      "openapi_route_request_body",
			Props: []*SchemaProp{
				{
					Name:     "description",
					GoName:   "Description",
					Typ:      "string",
					Required: true,
				},
				{
					Name:     "content",
					GoName:   "Content",
					Typ:      "hmap",
					HMapTyp:  new("object"),
					Ref:      new(".OpenApiObjectSchema"),
					Required: true,
				},
			},
		},

		{
			Name:       "OpenApiRouteResponse",
			PascalName: "OpenApiRouteResponse",
			RPath:      "openapi_route_response",
			Props: []*SchemaProp{
				{
					Name:     "description",
					GoName:   "Description",
					Typ:      "string",
					Required: true,
				},
				{
					Name:     "content",
					GoName:   "Content",
					Typ:      "hmap",
					HMapTyp:  new("object"),
					Ref:      new(".OpenApiObjectSchema"),
					Required: true,
				},
			},
		},

		{
			Name:       "OpenApiRouteSecurity",
			PascalName: "OpenApiRouteSecurity",
			RPath:      "openapi_route_security",
			Props: []*SchemaProp{
				{
					Name:     "values",
					GoName:   "Values",
					Typ:      "string",
					Required: true,
					Array:    true,
				},
			},
		},

		{
			Name:       "OpenApiRoute",
			PascalName: "OpenApiRoute",
			RPath:      "openapi_route",
			Props: []*SchemaProp{
				{
					Name:     "tags",
					GoName:   "Tags",
					Typ:      "string",
					Required: false,
					Array:    true,
				},
				{
					Name:     "summary",
					GoName:   "Summary",
					Typ:      "string",
					Required: false,
				},
				{
					Name:     "description",
					GoName:   "Description",
					Typ:      "string",
					Required: false,
				},
				{
					Name:     "security",
					GoName:   "Security",
					Typ:      "hmap",
					HMapTyp:  new("object"),
					Ref:      new(".OpenApiRouteSecurity"),
					Required: false,
				},
				{
					Name:     "parameters",
					GoName:   "Parameters",
					Typ:      "object",
					Required: false,
					Array:    true,
					Ref:      new(".OpenApiRouteParam"),
				},
				{
					Name:     "requestBody",
					GoName:   "RequestBody",
					Typ:      "object",
					Ref:      new(".OpenApiRouteRequestBody"),
					Required: false,
				},
				{
					Name:     "responses",
					GoName:   "Responses",
					Typ:      "hmap",
					HMapTyp:  new("object"),
					Ref:      new(".OpenApiRouteResponse"),
					Required: false,
				},
			},
		},

		{
			Name:       "OpenApiPath",
			PascalName: "OpenApiPath",
			RPath:      "openapi_path",
			Props: []*SchemaProp{
				{
					Name:     "get",
					GoName:   "Get",
					Typ:      "object",
					Ref:      new(".OpenApiRoute"),
					Required: false,
				},
				{
					Name:     "post",
					GoName:   "Post",
					Typ:      "object",
					Ref:      new(".OpenApiRoute"),
					Required: false,
				},
				{
					Name:     "put",
					GoName:   "Put",
					Typ:      "object",
					Ref:      new(".OpenApiRoute"),
					Required: false,
				},
				{
					Name:     "delete",
					GoName:   "Delete",
					Typ:      "object",
					Ref:      new(".OpenApiRoute"),
					Required: false,
				},
				{
					Name:     "head",
					GoName:   "Head",
					Typ:      "object",
					Ref:      new(".OpenApiRoute"),
					Required: false,
				},
			},
		},

		{
			Name:       "OpenApiInfoContent",
			PascalName: "OpenApiInfoContent",
			RPath:      "openapi_info_content",
			Props: []*SchemaProp{
				{
					Name:     "name",
					GoName:   "Name",
					Typ:      "string",
					Required: true,
				},
				{
					Name:     "url",
					GoName:   "URL",
					Typ:      "string",
					Required: true,
				},
				{
					Name:     "email",
					GoName:   "Email",
					Typ:      "string",
					Required: true,
				},
			},
		},

		{
			Name:       "OpenApiInfo",
			PascalName: "OpenApiInfo",
			RPath:      "openapi_info",
			Props: []*SchemaProp{
				{
					Name:     "title",
					GoName:   "Title",
					Typ:      "string",
					Required: true,
				},
				{
					Name:     "description",
					GoName:   "Description",
					Typ:      "string",
					Required: true,
				},
				{
					Name:     "version",
					GoName:   "Version",
					Typ:      "string",
					Required: true,
				},
				{
					Name:     "contact",
					GoName:   "Contact",
					Typ:      "object",
					Ref:      new(".OpenApiInfoContent"),
					Required: true,
				},
			},
		},

		{
			Name:       "OpenApiServer",
			PascalName: "OpenApiServer",
			RPath:      "openapi_server",
			Props: []*SchemaProp{
				{
					Name:     "url",
					GoName:   "URL",
					Typ:      "string",
					Required: true,
				},
				{
					Name:     "description",
					GoName:   "Description",
					Typ:      "string",
					Required: true,
				},
			},
		},

		{
			Name:       "OpenApiComponents",
			PascalName: "OpenApiComponents",
			RPath:      "openapi_components",
			Props: []*SchemaProp{
				{
					Name:     "schemas",
					GoName:   "Schemas",
					Typ:      "hmap",
					HMapTyp:  new("object"),
					Ref:      new(".OpenApiObjectSchema"),
					Required: true,
				},
				{
					Name:     "securitySchemes",
					GoName:   "SecuritySchemes",
					Typ:      "hmap",
					HMapTyp:  new("object"),
					Ref:      new(".OpenApiObjectSchema"),
					Required: true,
				},
			},
		},

		{
			Name:       "OpenApiConfig",
			PascalName: "OpenApiConfig",
			RPath:      "openapi_config",
			Props: []*SchemaProp{
				{
					Name:     "openapi",
					GoName:   "OpenApi",
					Typ:      "string",
					Required: true,
				},
				{
					Name:     "info",
					GoName:   "Info",
					Typ:      "object",
					Ref:      new(".OpenApiInfo"),
					Required: true,
				},
				{
					Name:     "servers",
					GoName:   "Servers",
					Typ:      "object",
					Ref:      new(".OpenApiServer"),
					Required: true,
					Array:    true,
				},
				{
					Name:     "paths",
					GoName:   "Paths",
					Typ:      "hmap",
					HMapTyp:  new("object"),
					Ref:      new(".OpenApiPath"),
					Required: true,
				},
				{
					Name:     "components",
					GoName:   "Components",
					Typ:      "object",
					Ref:      new(".OpenApiComponents"),
					Required: true,
				},
			},
		},
	}
}
