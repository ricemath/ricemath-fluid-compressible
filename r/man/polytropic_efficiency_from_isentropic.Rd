% Made by r/tools/generate.py. Do not edit.
\name{polytropic_efficiency_from_isentropic}
\alias{polytropic_efficiency_from_isentropic}
\alias{polytropic_efficiency_from_isentropic_f32}
\title{polytropic efficiency from isentropic}
\description{Converts an isentropic efficiency to a polytropic efficiency for a given pressure ratio.}
\usage{
polytropic_efficiency_from_isentropic(pressure_ratio, k, eta_s)
polytropic_efficiency_from_isentropic_f32(pressure_ratio, k, eta_s)
}
\arguments{
\item{pressure_ratio}{The outlet pressure over the inlet pressure. (no unit)}
\item{k}{The ratio of specific heats. (no unit)}
\item{eta_s}{The isentropic efficiency. (no unit)}
}
\value{One number: the polytropic efficiency (no unit).}
