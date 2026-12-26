% Made by r/tools/generate.py. Do not edit.
\name{isentropic_efficiency_from_polytropic}
\alias{isentropic_efficiency_from_polytropic}
\alias{isentropic_efficiency_from_polytropic_f32}
\title{isentropic efficiency from polytropic}
\description{Converts a polytropic efficiency to an isentropic efficiency for a given pressure ratio.}
\usage{
isentropic_efficiency_from_polytropic(pressure_ratio, k, eta_p)
isentropic_efficiency_from_polytropic_f32(pressure_ratio, k, eta_p)
}
\arguments{
\item{pressure_ratio}{The outlet pressure over the inlet pressure. (no unit)}
\item{k}{The ratio of specific heats. (no unit)}
\item{eta_p}{The polytropic efficiency. (no unit)}
}
\value{One number: the isentropic efficiency (no unit).}
