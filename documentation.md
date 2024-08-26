# Foreword
The goal of this file is to explain in detail how each element works. If only a quick reference is needed, consider taking a look at template file.
# File structure
The file starts with metadata section. Not all keywords must be present, but the end of the metadata section (`---`) is mandatory.
Keywords are listed in separate lines, each containing the data in a predefined format.
Available keywords:
- `tags`, syntax: `tags: FIRST_TAG;SECOND_TAG;THIRD_TAG`
# Documentation
## Box
Box is a section of text within a checklist that is visually separated from the rest of the checklist.
Syntax:
```
<box>
Text that is inside.
Newlines are allowed.
</box>
```
## Break
Visible separation in the checklist.
```
<break>
```
## Check 
### Standard check 
To create a standard check, just type it in the code. It'll have two default responses: `check` and `defer`.
```
This will be displayed as a check.
```
### Non-deferrable checks 
To disable deferring, add a custom responses check with only one response:
```
= <the only response - completed> This is the check text
```
### Custom responses check
To add custom responses, prefix the check with `=`, then provide the two possible responses in `< >` and separate them with a semicolon. Only then provide the text of the check:
```
= <first response - completed;second response - deferred> This is the check text.
```
## Comment
### Visible
To make a comment readable by the end user, prefix the line with `# `:
```
# This comment is visible to the end user.
```
### Not visible
To make a comment visible only to the person editing a checklist, use `// `:
```
// This is not visible in the checklist
```
## Conditional
Conditionals allow the user to choose one of many options and then follow the associated part of the checklist.
Start the conditional with `<?> ` and the conditional question in the same line. In the following lines, write the following answers inside of `< >` and `</ >`. Enclose the corresponding parts of a checklist inside of them. Nested conditionals are supported.
Ensure to close the conditional statement with `</?>`.
```
<?> My conditional
    <yes>
        Some checks 
        Some more checks
    </yes>
    <no>
        Some checks 
        Some more checks
    </no>
    <maybe>
        Some checks 
        Some more checks
    </maybe>
</?>
```
## End marker
It allows the user to end the checklist in a given spot. It is usable only after all preceding checks have been fulfilled.
```
<end>
```
It is automatically added at the end of the checklist.
## Links
Links can be placed within comments or boxes. They allow the user to open a new checklist. To create a link, place in double square brackets the relative path to the file from the root.
## Progress guards 
Progress guards deny access to the remainder of the checklist unless a condition is fulfilled.
### Acknowledge check
This check allows access only after the user has acknowledged (i.e. deferred or completed) all preceding checks.
```
<acknowledgecheck>
<acknowledgeCheck>
```
This check is not case sensitive to allow for more readable syntax.
### Completeness check
This check allows access only after the user has completed all preceding checks.
```
<progresscheck>
<progressCheck>
```
This check is not case sensitive to allow for more readable syntax.
## Variables
Variables can be defined with the following syntax:
```
@[variable name] [variable type] [Prompt]
```
For example
```
@my_age ui How old are you?
```
prompts the user for his age.
There are following types:
- `si` - signed integer
- `ui` - unsigned integer
- `fl` - floating point number
- `str` - string of text

To use a variable somewhere in the checklist, just use `@name`. It'll automatically be replaced. Variables can be used anywhere - even in if responses! 
### Expressions
Expressions allow you to perform some simple caalculations. Expressions ought to be placed between `@[` and `]@`. The variables within the expression still shall be preceded with `@`. For example, a shopping list check might look like this:
```
Buy @[@parents + @children]@ bananas for the whole family
```
And `@[@parents + @children]@` would be the sum of `@parents` and `@children`.
