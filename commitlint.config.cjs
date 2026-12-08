// Conventional Commits (https://www.conventionalcommits.org/) on every commit of a pull request: the standard types,
// scope optional; release-please reads them.
module.exports = {
  extends: ["@commitlint/config-conventional"],
  rules: { "subject-case": [0], "body-max-line-length": [0] },
};
