## ADDED Requirements

### Requirement: An endpoint dials only whom its caller lets it

An endpoint's caller MAY give it a list of the identities it may dial. With such a list, a dial to an identity not on it SHALL be refused before anything is sent or any address is tried, with an error that names the identity and says the endpoint was opened to dial only the identities its caller listed. With no list an endpoint SHALL dial any identity, as before. Both bodies SHALL decide alike.

#### Scenario: A listed identity is dialled

- **WHEN** A is opened with a dial list that holds B's identity, and B admits A
- **THEN** A's dial of B is connected, on the memory body and on the network body on the loopback address

#### Scenario: An unlisted identity is not dialled

- **WHEN** A is opened with a dial list that holds only B's identity, and A dials C, which admits A
- **THEN** no connection is made, C's caller sees nothing from A, and A's error names C's identity and says A may dial only the identities its caller listed, on both bodies

#### Scenario: Any identity by default

- **WHEN** A is opened with no dial list and dials C, which admits A
- **THEN** the connection is made
