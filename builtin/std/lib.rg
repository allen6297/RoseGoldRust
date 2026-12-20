trait Identifiable {
    fn id(self): UUID;
}

data UUID impl Identifiable {
    value: String;

    fn id(self): UUID {
        return UUID { value: value };
    }

    fn to_string(self): String {
        return value;
    }

    fn hex(self): String {
        return __str.replace(value, "-", "");
    }

    fn is_nil(self): Bool {
        return value == "00000000-0000-0000-0000-000000000000";
    }

    fn equals(self, other: UUID): Bool {
        return value == other.value;
    }
}

fn nil(): UUID {
    return UUID { value: "00000000-0000-0000-0000-000000000000" };
}

fn v4(): UUID {
    return UUID { value: __uuid.v4() };
}

fn valid(s: String): Bool {
    return __uuid.valid(s);
}

fn parse(s: String) throws: UUID {
    return UUID { value: try __uuid.parse(s) };
}
